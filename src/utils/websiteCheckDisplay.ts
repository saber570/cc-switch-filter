import type { WebsiteCheckStatus } from "@/lib/api/websiteCheck";

export type WebsiteCheckDisplay =
  | "checking"
  | "available"
  | "unavailable"
  | "unknown";

/** Shared by provider cards and the tray; quota and routing health are unrelated. */
export function websiteCheckDisplay(
  status: WebsiteCheckStatus | null | undefined,
  error = false,
  refreshing = false,
  now = Date.now(),
): WebsiteCheckDisplay {
  if (error) return "unknown";
  if (refreshing || !status || status.checking) return "checking";
  if (status.checkedAt != null && now - status.checkedAt > 11 * 60_000) {
    return "unknown";
  }
  return status.available === true
    ? "available"
    : status.available === false
      ? "unavailable"
      : "unknown";
}
