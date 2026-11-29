import { act, renderHook, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { useStreamCheck } from "@/hooks/useStreamCheck";
import { useWebsiteCheck } from "@/hooks/useWebsiteCheck";
import { streamCheckProvider } from "@/lib/api/connectivity-check";
import { websiteCheckApi } from "@/lib/api/websiteCheck";
import { toast } from "@/lib/toast";
import { createTestQueryClient } from "../utils/testQueryClient";

vi.mock("@/lib/api/connectivity-check", () => ({
  streamCheckProvider: vi.fn(),
}));
vi.mock("@/lib/api/websiteCheck", () => ({
  websiteCheckApi: { status: vi.fn(), refresh: vi.fn(), setEnabled: vi.fn() },
}));
vi.mock("@/lib/toast", () => ({
  toast: { success: vi.fn(), warning: vi.fn(), error: vi.fn() },
}));

const reachable = {
  status: "operational" as const,
  success: true,
  message: "Reachable",
  responseTimeMs: 775,
  httpStatus: 401,
  testedAt: 1,
  retryCount: 0,
};
const failedWebsite = {
  url: "https://example.com/",
  checking: false,
  available: false,
  checkedAt: Date.now() - 60_000,
  httpStatus: null,
  error: "DNS, TLS or connection failed",
};
const key = ["website-check", "codex", "p", failedWebsite.url];

function setup(observeWebsite = false) {
  const client = createTestQueryClient();
  client.setQueryData(key, failedWebsite);
  const otherKey = ["website-check", "claude", "p", failedWebsite.url];
  client.setQueryData(otherKey, failedWebsite);
  const view = renderHook(
    () => ({
      check: useStreamCheck("codex"),
      website: useWebsiteCheck(
        {
          id: "p",
          name: "Provider",
          settingsConfig: {},
          websiteUrl: failedWebsite.url,
          meta: { websiteCheckEnabled: observeWebsite },
        },
        "codex",
      ),
    }),
    {
      wrapper: ({ children }: { children: ReactNode }) => (
        <QueryClientProvider client={client}>{children}</QueryClientProvider>
      ),
    },
  );
  return { ...view, client, otherKey };
}

describe("manual connectivity check and website status", () => {
  it("clears the old website result only for the opted-in provider, without replacing it with API success", async () => {
    vi.mocked(streamCheckProvider).mockResolvedValue(reachable);
    vi.mocked(websiteCheckApi.refresh).mockResolvedValue(undefined);
    const { result, client, otherKey } = setup();
    await act(async () => {
      expect(
        await result.current.check.checkProvider("p", "Provider", true),
      ).toEqual(reachable);
    });
    expect(websiteCheckApi.refresh).toHaveBeenCalledTimes(1);
    expect(websiteCheckApi.refresh).toHaveBeenCalledWith("codex", "p");
    expect(client.getQueryData(key)).toBeNull();
    expect(client.getQueryData(otherKey)).toEqual(failedWebsite);
    expect(result.current.check.isChecking("p")).toBe(false);
  });

  it("refetches the independent website result even when the API address is reachable", async () => {
    vi.mocked(streamCheckProvider).mockResolvedValue(reachable);
    vi.mocked(websiteCheckApi.refresh).mockResolvedValue(undefined);
    vi.mocked(websiteCheckApi.status).mockResolvedValue(failedWebsite);
    const { result } = setup(true);
    await waitFor(() => expect(websiteCheckApi.status).toHaveBeenCalled());
    const freshFailure = {
      ...failedWebsite,
      checkedAt: Date.now(),
      httpStatus: 503,
      error: "HTTP 503",
    };
    vi.mocked(websiteCheckApi.status).mockResolvedValue(freshFailure);
    await act(async () => {
      await result.current.check.checkProvider("p", "Provider", true);
    });
    await waitFor(() =>
      expect(result.current.website.query.data).toEqual(freshFailure),
    );
    expect(toast.success).toHaveBeenCalled();
  });

  it("does not request website checks or discard cached results when the toggle is off", async () => {
    vi.mocked(streamCheckProvider).mockResolvedValue(reachable);
    const { result, client } = setup();
    await act(async () => {
      await result.current.check.checkProvider("p", "Provider");
    });
    expect(websiteCheckApi.refresh).not.toHaveBeenCalled();
    expect(client.getQueryData(key)).toEqual(failedWebsite);
  });

  it("keeps the API result if the independent website refresh fails and reports that failure", async () => {
    vi.mocked(streamCheckProvider).mockResolvedValue(reachable);
    vi.mocked(websiteCheckApi.refresh).mockRejectedValueOnce(
      new Error("IPC unavailable"),
    );
    const { result, client } = setup();
    await act(async () => {
      expect(
        await result.current.check.checkProvider("p", "Provider", true),
      ).toEqual(reachable);
    });
    expect(client.getQueryData(key)).toEqual(failedWebsite);
    expect(toast.error).toHaveBeenCalledWith("网站检测操作失败", {
      description: "IPC unavailable",
    });
    expect(result.current.check.isChecking("p")).toBe(false);
  });

  it("still refreshes the opted-in website when checking the API throws", async () => {
    vi.mocked(streamCheckProvider).mockRejectedValueOnce(
      new Error("API unavailable"),
    );
    vi.mocked(websiteCheckApi.refresh).mockResolvedValue(undefined);
    const { result, client } = setup();
    await act(async () => {
      expect(
        await result.current.check.checkProvider("p", "Provider", true),
      ).toBeNull();
    });
    expect(websiteCheckApi.refresh).toHaveBeenCalledTimes(1);
    expect(websiteCheckApi.refresh).toHaveBeenCalledWith("codex", "p");
    expect(client.getQueryData(key)).toBeNull();
    expect(result.current.check.isChecking("p")).toBe(false);
  });
});
