import { QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { AboutSection } from "@/components/settings/AboutSection";
import { createTestQueryClient } from "../utils/testQueryClient";

const api = vi.hoisted(() => ({
  openExternal: vi.fn(async () => {}),
}));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, options?: { version?: string }) =>
      options?.version !== undefined ? `${key}:${options.version}` : key,
    i18n: {
      resolvedLanguage: "en",
      language: "en",
    },
  }),
}));

vi.mock("@/lib/api", () => ({
  settingsApi: api,
  providersApi: { updateTrayMenu: vi.fn(async () => {}) },
}));

vi.mock("@/lib/toast", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

vi.mock("@/components/WhatsNewDialog", () => ({
  WhatsNewDialog: () => null,
}));

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: vi.fn(async () => "1.0.3"),
}));

describe("SwitchPlus AboutSection", () => {
  it("shows the personal version without application update controls", async () => {
    render(<AboutSection isPortable={false} usageEnabled={false} />);
    expect(await screen.findByText("v1.0.3")).toBeInTheDocument();
    expect(screen.getByText("SwitchPlus")).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "settings.checkForUpdates" }),
    ).not.toBeInTheDocument();
    expect(screen.queryByRole("switch")).not.toBeInTheDocument();
  });

  it("renders the flowing-noise annual report entry button and opens the modal", async () => {
    const client = createTestQueryClient();
    render(
      <QueryClientProvider client={client}>
        <AboutSection isPortable={false} />
      </QueryClientProvider>,
    );
    await screen.findByText("v1.0.3");

    const entryButton = screen.getByRole("button", {
      name: "usage.annualReport.entryButton",
    });
    expect(entryButton).toHaveClass("annual-flow-btn");

    await userEvent.click(entryButton);
    expect(
      await screen.findByRole("dialog", {
        name: /^usage\.annualReport\.shell\.title/,
      }),
    ).toBeInTheDocument();
    client.clear();
  });

  it("hides the annual report entry button when usage feature is disabled", async () => {
    const client = createTestQueryClient();
    render(
      <QueryClientProvider client={client}>
        <AboutSection isPortable={false} usageEnabled={false} />
      </QueryClientProvider>,
    );
    await screen.findByText("v1.0.3");

    expect(
      screen.queryByRole("button", {
        name: "usage.annualReport.entryButton",
      }),
    ).not.toBeInTheDocument();
    client.clear();
  });
});
