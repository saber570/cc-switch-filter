use super::*;
use crate::{
    database::Database,
    mode::stack::StackTarget,
    provider::{Provider, ProviderMeta},
};
use std::sync::Arc;
use tokio::sync::Mutex;

fn compaction_test_provider(addr: std::net::SocketAddr, format: &str) -> Provider {
    let mut provider = Provider::with_id(
        format!("v9-{format}"),
        format.into(),
        json!({
            "auth":{"OPENAI_API_KEY":"test-only"},
            "config":format!("model_provider = \"custom\"\nmodel = \"test-model\"\n[model_providers.custom]\nbase_url = \"http://{addr}/v1\"\nwire_api = \"responses\"\n")
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        api_format: Some(format.into()),
        codex_v9_filter: Some(true),
        ..Default::default()
    });
    provider
}

async fn send_compaction_test_request(
    state: &ProxyState,
    provider: Provider,
    body: Value,
) -> Vec<Value> {
    send_compaction_test_request_with_headers(state, provider, body, http::HeaderMap::new()).await
}

async fn send_compaction_test_request_with_headers(
    state: &ProxyState,
    provider: Provider,
    body: Value,
    headers: http::HeaderMap,
) -> Vec<Value> {
    let ctx = RequestContext::new(
        state,
        &body,
        &headers,
        AppType::Codex,
        "Codex",
        "codex",
        Some(StackTarget {
            provider,
            upstream_model: "test-model".into(),
            original_model: "test-model".into(),
        }),
    )
    .await
    .unwrap();
    let response = dispatch_responses_request(
        state.clone(),
        ctx,
        AppType::Codex,
        http::Method::POST,
        "/responses".into(),
        body.clone(),
        Bytes::from(serde_json::to_vec(&body).unwrap()),
        headers,
        http::Extensions::new(),
        ResponsesEndpoint::Responses,
        None,
    )
    .await
    .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .lines()
        .filter_map(|line| line.strip_prefix("data: "))
        .filter_map(|data| serde_json::from_str(data).ok())
        .collect()
}

#[tokio::test]
async fn codex_v9_and_native_compat_preserve_plaintext_model_and_tool_results() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let seen_headers = Arc::new(Mutex::new(Vec::<http::HeaderMap>::new()));
    let records = seen.clone();
    let header_records = seen_headers.clone();
    let app = axum::Router::new().fallback(axum::routing::post(move |headers: http::HeaderMap, Json(body): Json<Value>| {
        let records = records.clone();
        let header_records = header_records.clone();
        async move {
            records.lock().await.push(body);
            header_records.lock().await.push(headers);
            ([("content-type", "text/event-stream")],
             "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"r\",\"status\":\"completed\",\"output\":[]}}\n\n")
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let state = ProxyState::for_test(Arc::new(Database::memory().unwrap()));
    let headers = http::HeaderMap::from_iter([
        (
            http::HeaderName::from_static("session_id"),
            http::HeaderValue::from_static("v9-session"),
        ),
        (
            http::HeaderName::from_static("x-codex-beta-features"),
            http::HeaderValue::from_static("responses"),
        ),
        (
            http::HeaderName::from_static("chatgpt-account-id"),
            http::HeaderValue::from_static("private-account"),
        ),
        (
            http::header::AUTHORIZATION,
            http::HeaderValue::from_static("Bearer client-login"),
        ),
    ]);
    send_compaction_test_request_with_headers(&state, compaction_test_provider(addr, "openai_responses"), json!({
        "model":"test-model","stream":true,"reasoning":{"effort":"high","context":"all_turns"},
        "service_tier":"priority",
        "include":["reasoning.encrypted_content","output.encrypted_content"],
        "access_programs":["private"],"stream_options":{"reasoning_summary_delivery":"auto"},
        "input":[
            {"type":"reasoning","encrypted_content":"old reasoning"},
            {"type":"configuration_update","reasoning":{"effort":"low"}},
            {"type":"message","role":"user","content":"Keep this question","encrypted_content":"auxiliary",
             "internal_chat_message_metadata_passthrough":{"private":true}},
            {"type":"function_call","call_id":"pair","name":"read","arguments":"{\"path\":\"old\",\"path\":\"new\"}",
             "encrypted_content":"auxiliary","encrypted_function_args":"auxiliary"},
            {"type":"function_call_output","call_id":"pair","output":"paired result"},
            {"type":"function_call_output","output":"unpaired result"}
        ]
    }), headers).await;
    let requests = seen.lock().await;
    assert_eq!(requests.len(), 1);
    let sent = &requests[0];
    assert_eq!(sent["model"], "test-model");
    // The latest configuration_update overrides the original reasoning effort.
    assert_eq!(sent["reasoning"]["effort"], "low");
    assert_eq!(sent["reasoning"]["context"], "all_turns");
    assert_eq!(sent["service_tier"], "priority");
    let forwarded_headers = seen_headers.lock().await;
    assert_eq!(forwarded_headers.len(), 1);
    assert_eq!(forwarded_headers[0]["session_id"], "v9-session");
    assert_eq!(forwarded_headers[0]["x-codex-beta-features"], "responses");
    assert!(!forwarded_headers[0].contains_key("chatgpt-account-id"));
    assert_eq!(
        forwarded_headers[0][http::header::AUTHORIZATION],
        "Bearer test-only"
    );
    assert!(sent.get("access_programs").is_none());
    assert!(sent.get("stream_options").is_none());
    let serialized = sent.to_string();
    for private in [
        "encrypted_content",
        "encrypted_function_args",
        "configuration_update",
        "internal_chat_message_metadata_passthrough",
    ] {
        assert!(!serialized.contains(private), "{serialized}");
    }
    let input = sent["input"].as_array().unwrap();
    assert!(serialized.contains("Keep this question"));
    let call = input
        .iter()
        .find(|item| item["type"] == "function_call")
        .unwrap();
    assert_eq!(call["call_id"], "pair");
    assert_eq!(call["arguments"], "{\"path\":\"new\"}");
    assert!(input
        .iter()
        .any(|item| item["type"] == "function_call_output"
            && item["call_id"] == "pair"
            && item["output"] == "paired result"));
    assert!(input
        .iter()
        .any(|item| item["type"] == "message" && item.to_string().contains("unpaired result")));
    server.abort();
}

#[tokio::test]
async fn codex_v9_compaction_roundtrips_and_replays_across_provider_protocols() {
    use crate::proxy::providers::codex_compaction::{decode_compaction_summary, COMPACT_PROMPT};
    const SUMMARY: &str = "已完成：修复路由；下一步：保留工具结果并运行测试。";
    let _ = rustls::crypto::ring::default_provider().install_default();
    let seen = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
    let records = seen.clone();
    let app = axum::Router::new().fallback(axum::routing::post(move |uri: http::Uri, Json(body): Json<Value>| {
        let records = records.clone();
        async move {
            records.lock().await.push((uri.path().to_owned(), body));
            let events = if uri.path().ends_with("/chat/completions") {
                vec![json!({"id":"chat-summary","model":"test-model","choices":[{"index":0,"delta":{"role":"assistant","content":SUMMARY},"finish_reason":null}]}),
                    json!({"id":"chat-summary","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]})]
            } else if uri.path().ends_with("/messages") {
                vec![json!({"type":"message_start","message":{"id":"msg-summary","type":"message","role":"assistant","model":"test-model","content":[],"usage":{"input_tokens":10,"output_tokens":0}}}),
                    json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
                    json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":SUMMARY}}),
                    json!({"type":"content_block_stop","index":0}),
                    json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":10}}),
                    json!({"type":"message_stop"})]
            } else {
                assert!(uri.path().ends_with("/responses"), "unexpected upstream path: {uri}");
                vec![json!({"type":"response.completed","response":{"id":"resp-summary","status":"completed","output":[{"type":"message","role":"assistant","content":[{"type":"output_text","text":SUMMARY}]}]}})]
            };
            let mut sse = events.iter().map(|event| {
                let name = event["type"].as_str().map(|name| format!("event: {name}\n")).unwrap_or_default();
                format!("{name}data: {event}\n\n")
            }).collect::<String>();
            if uri.path().ends_with("/chat/completions") { sse.push_str("data: [DONE]\n\n"); }
            ([("content-type", "text/event-stream")], sse)
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let state = ProxyState::for_test(Arc::new(Database::memory().unwrap()));
    for source in ["openai_responses", "openai_chat", "anthropic"] {
        let events = send_compaction_test_request(
            &state,
            compaction_test_provider(addr, source),
            json!({
                "model":"test-model","stream":true,"input":[
                    {"type":"reasoning","encrypted_content":"discard old reasoning"},
                    {"role":"user","content":"Please retain the work so far"},
                    {"type":"compaction_trigger"}
                ]
            }),
        )
        .await;
        let completed = events
            .iter()
            .find(|event| event["type"] == "response.completed")
            .unwrap_or_else(|| panic!("{source} compaction did not complete: {events:?}"));
        let items = completed["response"]["output"].as_array().unwrap();
        let compact: Vec<_> = items
            .iter()
            .filter(|item| item["type"] == "compaction")
            .collect();
        assert_eq!(compact.len(), 1, "{source}");
        assert_eq!(
            decode_compaction_summary(compact[0]["encrypted_content"].as_str().unwrap()).as_deref(),
            Some(SUMMARY)
        );
        let sent = seen.lock().await.last().unwrap().1.to_string();
        assert!(
            sent.contains(COMPACT_PROMPT.lines().next().unwrap()),
            "{source}: {sent}"
        );
        assert!(!sent.contains("compaction_trigger"));
        for destination in ["openai_responses", "openai_chat", "anthropic"] {
            let replay = json!({"model":"test-model","stream":true,"input":[
                compact[0], {"role":"user","content":"Continue from the summary"}
            ]});
            let events = send_compaction_test_request(
                &state,
                compaction_test_provider(addr, destination),
                replay,
            )
            .await;
            assert!(
                events
                    .iter()
                    .any(|event| event["type"] == "response.completed"),
                "{source} -> {destination}: {events:?}"
            );
            let sent = seen.lock().await.last().unwrap().1.to_string();
            assert!(sent.contains(SUMMARY), "{source} -> {destination}: {sent}");
            assert!(sent.contains("Continue from the summary"));
            assert!(!sent.contains("ccswitch-compaction-v1:"));
            assert!(!sent.contains("encrypted_content"));
        }
    }
    assert_eq!(seen.lock().await.len(), 12);
    server.abort();
}

#[tokio::test]
async fn codex_v9_defaults_filter_and_retry_through_real_http_forwarder() {
    for (legacy_setting, error_code) in [
        (None, "stream_incomplete"),
        (Some(false), "stream_incomplete"),
        (Some(true), "server_error"),
        (None, "bad_response"),
        (None, "gateway_queue_full"),
    ] {
        let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
        let records = seen.clone();
        let app = axum::Router::new().route("/v1/responses", axum::routing::post(move |Json(body): Json<Value>| {
            let records = records.clone();
            async move {
                let mut calls = records.lock().await;
                calls.push(body);
                if calls.len() == 1 && error_code == "gateway_queue_full" {
                    return (StatusCode::TOO_MANY_REQUESTS, Json(json!({"error":{
                        "code":error_code, "type":"rate_limit_error",
                        "message":"Too many pending requests, please retry later"
                    }}))).into_response();
                }
                let events = if calls.len() == 1 {
                    vec![json!({"type":"response.output_item.added","item":{"type":"function_call","name":"never_run"}}),
                        json!({"type":"response.failed","response":{"error":{"code":error_code}}})]
                } else { vec![json!({"type":"response.completed","response":{"id":"resp_ok","status":"completed","output":[]}})] };
                let text = events.into_iter().map(|event| format!("event: {}\ndata: {event}\n\n",event["type"].as_str().unwrap())).collect::<String>();
                ([("content-type","text/event-stream")],text).into_response()
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let state = ProxyState::for_test(Arc::new(Database::memory().unwrap()));
        let mut provider = Provider::with_id(
            "v9-test".into(),
            "V9 Test".into(),
            json!({
                "auth":{"OPENAI_API_KEY":"test-only"},
                "config":format!("model_provider = \"custom\"\nmodel = \"test-model\"\n[model_providers.custom]\nbase_url = \"http://{addr}/v1\"\nwire_api = \"responses\"\n")
            }),
            None,
        );
        provider.meta = Some(ProviderMeta {
            codex_v9_filter: legacy_setting,
            ..Default::default()
        });
        let body = json!({"model":"test-model","stream":true,"reasoning":{"effort":"high"},"input":[
            {"type":"reasoning","id":"rs_old","encrypted_content":"opaque"},
            {"role":"user","id":"msg_old","content":"hello"}
        ]});
        let ctx = RequestContext::new(
            &state,
            &body,
            &http::HeaderMap::new(),
            AppType::Codex,
            "Codex",
            "codex",
            Some(StackTarget {
                provider,
                upstream_model: "test-model".into(),
                original_model: "test-model".into(),
            }),
        )
        .await
        .unwrap();
        let response = dispatch_responses_request(
            state,
            ctx,
            AppType::Codex,
            http::Method::POST,
            "/v1/responses".into(),
            body.clone(),
            Bytes::from(serde_json::to_vec(&body).unwrap()),
            http::HeaderMap::new(),
            http::Extensions::new(),
            ResponsesEndpoint::Responses,
            None,
        )
        .await
        .unwrap();
        let text = String::from_utf8(
            axum::body::to_bytes(response.into_body(), 1024 * 1024)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        let calls = seen.lock().await;
        assert_eq!(calls.len(), 2);
        assert!(!text.contains("never_run"));
        assert!(text.contains("resp_ok"));
        for call in calls.iter() {
            assert_eq!(call["model"], "test-model");
            assert_eq!(call["input"].as_array().unwrap().len(), 1);
            assert!(call["input"][0].get("id").is_none());
            assert_eq!(call["reasoning"]["effort"], "high");
        }
        server.abort();
    }
}

#[tokio::test]
async fn codex_v9_keeps_filtered_history_across_failover_and_outer_retry() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let seen = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
    let records = seen.clone();
    let app = axum::Router::new().fallback(axum::routing::post(
        move |uri: http::Uri, Json(body): Json<Value>| {
            let records = records.clone();
            async move {
                let mut calls = records.lock().await;
                calls.push((uri.path().to_owned(), body));
                if uri.path().starts_with("/first/") {
                    return (
                        StatusCode::SERVICE_UNAVAILABLE,
                        Json(json!({"error":{"type":"server_error","message":"try next provider"}})),
                    )
                        .into_response();
                }
                let event = if calls.len() == 2 {
                    json!({"type":"response.failed","response":{"error":{"code":"stream_incomplete"}}})
                } else {
                    json!({"type":"response.completed","response":{"id":"replayed_ok","status":"completed","output":[]}})
                };
                (
                    [("content-type", "text/event-stream")],
                    format!("event: {}\ndata: {event}\n\n", event["type"].as_str().unwrap()),
                )
                    .into_response()
            }
        },
    ));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let state = ProxyState::for_test(Arc::new(Database::memory().unwrap()));
    for (index, id) in ["first", "second"].into_iter().enumerate() {
        let mut provider = compaction_test_provider(addr, "openai_responses");
        provider.id = id.into();
        provider.name = id.into();
        provider.sort_index = Some(index);
        provider.settings_config["config"] = json!(format!(
            "model_provider = \"switchplus\"\nmodel = \"test-model\"\n[model_providers.switchplus]\nbase_url = \"http://{addr}/{id}/v1\"\nwire_api = \"responses\"\n"
        ));
        state.db.save_provider(&AppType::Codex, &provider).unwrap();
        state.db.add_to_failover_queue(&AppType::Codex, id).unwrap();
    }
    let mut config = state
        .db
        .get_proxy_config_for_app(&AppType::Codex)
        .await
        .unwrap();
    config.auto_failover_enabled = true;
    config.max_retries = 1;
    state.db.update_proxy_config_for_app(config).await.unwrap();
    let request = axum::http::Request::builder()
        .method(http::Method::POST)
        .uri("/v1/responses")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(
            json!({
                "model":"test-model", "stream":true, "store":true,
                "reasoning":{"effort":"high"}, "include":["reasoning.encrypted_content"],
                "input":[
                    {"type":"reasoning","id":"rs_old","encrypted_content":"old reasoning"},
                    {"type":"message","role":"user","id":"msg_old","content":"keep this question"}
                ]
            })
            .to_string(),
        ))
        .unwrap();
    let response = handle_responses_for_app(
        state,
        request,
        AppType::Codex,
        "Codex",
        "codex",
        ResponsesEndpoint::Responses,
    )
    .await
    .unwrap();
    let output = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    assert!(String::from_utf8_lossy(&output).contains("replayed_ok"));
    let calls = seen.lock().await;
    assert_eq!(
        calls
            .iter()
            .map(|(path, _)| path.as_str())
            .collect::<Vec<_>>(),
        [
            "/first/v1/responses",
            "/second/v1/responses",
            "/first/v1/responses",
            "/second/v1/responses"
        ]
    );
    for (path, body) in calls.iter() {
        assert_eq!(body["model"], "test-model", "{path}");
        assert_eq!(body["reasoning"]["effort"], "high", "{path}");
        assert_eq!(body["store"], false, "{path}");
        let input = body["input"].as_array().unwrap();
        assert_eq!(input.len(), 1, "{path}: {body}");
        assert!(input[0].get("id").is_none(), "{path}: {body}");
        assert!(input[0].to_string().contains("keep this question"));
        assert!(
            !body.to_string().contains("encrypted_content"),
            "{path}: {body}"
        );
    }
    server.abort();
}

#[tokio::test]
async fn codex_v9_replays_search_history_without_orphaned_native_calls() {
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let records = seen.clone();
    let app = axum::Router::new().fallback(axum::routing::post(move |Json(body): Json<Value>| {
        let records = records.clone();
        async move {
            let items = body["input"].as_array().unwrap();
            if items.iter().any(|item| item["type"] == "web_search_call") {
                return (StatusCode::BAD_REQUEST, [("content-type", "application/json")],
                    json!({"error":{"type":"invalid_request_error","message":"web_search_call was provided without its required reasoning item"}}).to_string());
            }
            records.lock().await.push(body);
            let completed = json!({"type":"response.completed","response":{
                "id":"search-continued","status":"completed","model":"test-model",
                "output":[{"type":"web_search_call","id":"ws_new","status":"completed",
                    "action":{"type":"search","query":"follow-up"}}]
            }});
            (StatusCode::OK, [("content-type", "text/event-stream")],
                format!("event: response.completed\ndata: {completed}\n\n"))
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let state = ProxyState::for_test(Arc::new(Database::memory().unwrap()));
    let events = send_compaction_test_request(&state, compaction_test_provider(addr, "openai_responses"),
        json!({"model":"test-model","stream":true,"input":[
            {"type":"reasoning","id":"rs_old","encrypted_content":"old-resource"},
            {"type":"web_search_call","id":"ws_old","status":"completed",
                "action":{"type":"search","queries":["retry compatibility"],
                    "sources":[{"url":"https://example.com/docs","title":"Docs"}]}},
            {"type":"message","role":"assistant","content":[{"type":"output_text","text":"Found the fix",
                "annotations":[{"type":"url_citation","url":"https://example.com/docs","title":"Docs","start_index":0,"end_index":13}]}]},
            {"role":"user","content":"Continue from the search"}
        ]})).await;
    let records = seen.lock().await;
    assert_eq!(records.len(), 1);
    let sent = &records[0];
    assert_eq!(sent["model"], "test-model");
    assert!(sent["input"]
        .as_array()
        .unwrap()
        .iter()
        .all(|item| item["type"] != "reasoning"));
    let history = sent["input"].to_string();
    assert!(history.contains("retry compatibility"));
    assert!(history.contains("https://example.com/docs"));
    assert!(history.contains("url_citation"));
    assert!(history.contains("Continue from the search"));
    assert!(!history.contains("ws_old"));
    assert_eq!(
        events.last().unwrap()["response"]["output"][0]["id"],
        "ws_new"
    );
    server.abort();
}

#[tokio::test]
async fn codex_v9_preserves_reasoning_only_failure_and_truncation_from_chat() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let _ = rustls::crypto::ring::default_provider().install_default();
    for (reasoning_field, finish_reason, terminal) in [
        ("reasoning_content", "stop", "response.failed"),
        ("reasoning_content", "length", "response.incomplete"),
        ("reasoning_text", "stop", "response.failed"),
        ("reasoning_text", "length", "response.incomplete"),
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let app = axum::Router::new().fallback(axum::routing::post(move || {
            let seen = seen.clone();
            async move {
                seen.fetch_add(1, Ordering::SeqCst);
                let chunk = json!({
                    "id": "chatcmpl-reasoning-only", "model": "test-model",
                    "choices": [{"delta": {(reasoning_field): "private partial reasoning"},
                        "finish_reason": finish_reason}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 20}
                });
                (
                    [("content-type", "text/event-stream")],
                    format!("data: {chunk}\n\ndata: [DONE]\n\n"),
                )
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let state = ProxyState::for_test(Arc::new(Database::memory().unwrap()));
        let events = send_compaction_test_request(
            &state,
            compaction_test_provider(addr, "openai_chat"),
            json!({"model":"test-model", "stream":true,
                "input":[{"role":"user", "content":"Answer briefly"}]}),
        )
        .await;
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "do not replay {reasoning_field} / {finish_reason}"
        );
        assert_eq!(events.last().unwrap()["type"], terminal);
        assert!(!events
            .iter()
            .any(|event| event["type"] == "response.completed"));
        if finish_reason == "stop" {
            let delivered = serde_json::to_string(&events).unwrap();
            assert!(delivered.contains("upstream_reasoning_only_turn"));
            assert!(!delivered.contains("private partial reasoning"));
        } else {
            assert_eq!(
                events.last().unwrap()["response"]["incomplete_details"]["reason"],
                "max_output_tokens"
            );
        }
        server.abort();
    }
}
