import { callApi, readFailure } from "@/lib/api/client";

export interface Invite {
  email: string;
  workspaceName: string;
  roleLabel: string;
  inviterName: string | null;
  /** Whether this address already has a Slatepencil account. */
  hasAccount: boolean;
}

export type InviteResult =
  | { status: "valid"; invite: Invite }
  | { status: "invalid" }
  | { status: "expired" }
  | { status: "error" };

export async function lookupInvite(token: string): Promise<InviteResult> {
  if (!token.trim()) return { status: "invalid" };

  try {
    const response = await callApi(`/v1/invitations/${encodeURIComponent(token)}`);
    if (!response.ok) return { status: "error" };
    const body = (await response.json()) as
      ({ status: "valid" } & Invite) | { status: "expired" | "invalid" };
    if (body.status === "valid") {
      const { email, workspaceName, roleLabel, inviterName, hasAccount } = body;
      return {
        status: "valid",
        invite: { email, workspaceName, roleLabel, inviterName, hasAccount },
      };
    }
    return { status: body.status };
  } catch {
    return { status: "error" };
  }
}

/** Joins the workspace. A new person sends a name and password; someone with an account sends neither. */
export async function acceptInvite(
  token: string,
  details: { name?: string; password?: string },
): Promise<void> {
  const response = await callApi(`/v1/invitations/${encodeURIComponent(token)}/accept`, {
    method: "POST",
    body: JSON.stringify(details),
  });
  if (!response.ok) throw await readFailure(response, "We could not add you to the workspace.");
}
