import { callApi, readFailure } from "@/lib/api/client";

/** Where a guardian stands with the parent portal. */
export type PortalStatus = "none" | "invited" | "expired" | "active";

const BASE = "/v1/portal-access";
const FALLBACK = "Something went wrong. Try again.";

/** Where each of a student's guardians stands, by guardian id. */
export async function fetchPortalAccess(studentId: string): Promise<Record<string, PortalStatus>> {
  const response = await callApi(`${BASE}/students/${encodeURIComponent(studentId)}`);
  if (!response.ok) throw await readFailure(response, FALLBACK);
  const body = (await response.json()) as {
    guardians: { guardianId: string; status: PortalStatus }[];
  };
  return Object.fromEntries(body.guardians.map((item) => [item.guardianId, item.status]));
}

/** Mails the guardian a link to the portal. Refused with the reason when it cannot be sent. */
export async function inviteGuardian(guardianId: string): Promise<void> {
  const response = await callApi(`${BASE}/invitations`, {
    method: "POST",
    body: JSON.stringify({ guardianIds: [guardianId] }),
  });
  if (!response.ok) throw await readFailure(response, FALLBACK);
  const result = (await response.json()) as { sent: number; skipped: { reason: string }[] };
  if (result.sent === 0) {
    throw new Error(result.skipped[0]?.reason ?? "The invitation could not be sent.");
  }
}

/** Withdraws the invitation or takes the parent's access away. */
export async function revokeGuardian(guardianId: string): Promise<void> {
  const response = await callApi(`${BASE}/guardians/${encodeURIComponent(guardianId)}`, {
    method: "DELETE",
  });
  if (!response.ok) throw await readFailure(response, FALLBACK);
}
