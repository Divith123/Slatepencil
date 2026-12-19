import { callApi, readFailure } from "@/lib/api/client";
import type { PortalNotice } from "./types";

/** The next page of notices, after the ones already shown. */
export async function fetchNotices(
  limit: number,
  offset: number,
): Promise<{ notices: PortalNotice[]; total: number }> {
  const response = await callApi(`/v1/portal/notices?limit=${limit}&offset=${offset}`);
  if (!response.ok) throw await readFailure(response, "They could not be loaded. Try again.");
  return (await response.json()) as { notices: PortalNotice[]; total: number };
}

/** Notes that the parent opened these notices. */
export async function markNoticesRead(ids: readonly string[]): Promise<void> {
  if (ids.length === 0) return;
  const response = await callApi("/v1/portal/notices/read", {
    method: "POST",
    body: JSON.stringify({ ids }),
  });
  if (!response.ok) throw await readFailure(response, "It could not be noted. Try again.");
}

/** Confirms a notice that asks to be confirmed. */
export async function confirmNotice(id: string): Promise<void> {
  const response = await callApi(`/v1/portal/notices/${encodeURIComponent(id)}/acknowledge`, {
    method: "POST",
  });
  if (!response.ok) throw await readFailure(response, "It could not be confirmed. Try again.");
}
