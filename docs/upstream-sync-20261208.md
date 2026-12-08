# 2026-12-08 上游同步与 1.0.3 发布记录

## 来源与范围

- 从个人分支 `3ca86e2494ff5c1dee06db1cd93ac00b38fe917a` 继续，完整合入上游 `9e598900b54050701c60b485979c17e43e2a7c2f`（4.0.50 及后续提交）。相较上次的 `519440492` 共新增 59 个上游提交。
- 在 `codex/sync-upstream-20261208` 使用普通 Git merge 保留共同历史。先保存前轮已解决的 4.0.49 合并 `b69fb0299`，再合入 4.0.50，最终一起验证并合回 `switchplus-personal`。
- 用户于 2026-12-08 明确要求更新代码、打包安装并升级版本，产品升级为 **1.0.3**；数据库仍为 **schema 31**。package、Cargo、Cargo.lock 和 Tauri 版本同步更新。
- 依赖声明与锁定依赖没有升级；Cargo.lock 只更新本产品版本。

## 合入内容

- 纳入终端启动时保留 shell alias/function、工具探测失败缓存与重试、桌面应用首次启动前识别，以及 Claude 分叉会话项目路径恢复。
- 代理纳入纯文本附件转换、系统根证书、Grok Build annotations、空 finish_reason、额度保护缓存、导入/恢复后的全局代理刷新及故障转移写回解耦。
- Antigravity 纳入 Gemini 4 模型、推理档位与 /effort、网关深链模型表、系统配置覆盖提示和历史用量恢复。
- 纳入 WorkBuddy Chat 预设、供应商复制排序、应用列表统一排序与设置快捷导航、用量表排序、DeepSeek Harness 压缩计费、OpenCode 写入失败回滚和 WebDAV 中断重试。

## SwitchPlus 适配

- 保留名称、图标、chow 发布者、`com.chow.switchplus`、`switchplus`、`.switchplus`、新配置默认端口 15731、Windows 安装身份及配置所有权保护；已有端口沿用原值。
- 保留 V9 常开、整轮缓冲、失败输出清理、重试及可移植摘要压缩；上游响应处理仍在 V9 包装的正常转发路径中运行。
- 保留网站检测及状态点，将网站监控的弱引用接入新的后台故障转移状态，保证恢复 AppState 时复用原监控实例。
- 预设前缀清理同时识别 `switchplus-` 和历史 `cc-switch-`。MCode、Kimi、Qoder、Copilot 使用上游的新短键规则，Pi 自身继续使用独立前缀。
- 新增应用排序缓存及侧栏测试使用 SwitchPlus 命名；新增深链测试改为 `switchplus://`；终端启动凭据中转变量继续使用独立名称；新增界面提示显示 SwitchPlus。
- 保留原有 SudoCode 直接注册链接和真实来源归属。没有恢复应用自身 updater 插件或更新入口。

## 验证

macOS ARM64，Node 22.22.1、pnpm 10.12.3、Rust 1.95。测试使用独立 HOME、SWITCHPLUS_TEST_HOME、AppData 与临时数据库，不使用运行中软件配置或数据库。

- 前端全套 379 个测试文件、5,140 项用例通过；最后的文案、缓存键及前缀断言调整后，相关 7 个文件、98 项复测通过，不重复计入总数。
- Rust 库 5,546 项通过，13 项按原有标记忽略；集成测试 243 项、身份/历史数据库升级测试 3 项通过。覆盖数据库迁移/导入导出、代理/V9/压缩、网站状态及故障转移。
- TypeScript、Knip、Rust 格式、全目标 Clippy（`--all-targets -- -D warnings`）通过。修改过的前端文件格式检查中，上游新增 JSON 夹具的格式已统一。
- 前轮 4.0.49 的 4 项 WorkBuddy socket 测试失败来自嵌套临时路径超过 Unix socket 长度限制；本轮改用 `/tmp` 下短路径，全部通过。
- 版本升级后另行核对构建身份、版本一致性并执行正式发布构建。安装结果及安装包校验记录保存在本次 `release/macos/` 交付目录。

完整命令与日志：`/tmp/sp08-teaaf6of/`，目录指针：`/tmp/switchplus-sync-20261208-testdir`。
本轮只在 Mac ARM64 构建安装；Windows/Linux 实机运行、真实账号和付费供应商请求未验证。源码没有推送到远程。
