import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/workspace", "Something went wrong. Try again.");

export interface InviteResult {
  sent: string[];
  skipped: { email: string; reason: string }[];
}

export async function inviteMembers(emails: string[], role: string): Promise<InviteResult> {
  const response = await send("/invitations", {
    method: "POST",
    body: JSON.stringify({ emails, role: role || undefined }),
  });
  return (await response.json()) as InviteResult;
}

export async function resendInvitation(id: string): Promise<void> {
  await send(`/invitations/${encodeURIComponent(id)}/resend`, { method: "POST" });
}

export async function revokeInvitation(id: string): Promise<void> {
  await send(`/invitations/${encodeURIComponent(id)}`, { method: "DELETE" });
}

export async function changeMemberRole(id: string, role: string): Promise<void> {
  await send(`/members/${encodeURIComponent(id)}`, {
    method: "PATCH",
    body: JSON.stringify({ role }),
  });
}

export async function removeMember(id: string): Promise<void> {
  await send(`/members/${encodeURIComponent(id)}`, { method: "DELETE" });
}
