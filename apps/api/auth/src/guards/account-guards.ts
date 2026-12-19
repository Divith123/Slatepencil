import { APIError } from "better-auth/api";
import type { Sql } from "postgres";

/** The role of a parent invited to the portal; the same value as `authz::roles::PORTAL_ROLE`. */
const PORTAL_ROLE = "guardian";

/**
 * Why an account cannot be closed, in words, or null when it can. An account that founded
 * institutions is still holding them up: closing it would close them, with every student, fee and
 * record in them.
 */
export function whyNotClose(founded: readonly string[]): string | null {
  if (founded.length === 0) return null;
  const named =
    founded.length === 1
      ? `${founded[0]}`
      : `${founded.slice(0, -1).join(", ")} and ${founded.at(-1)}`;
  return founded.length === 1
    ? `This account founded ${named}, and closing it would close ${named} with it. Delete the institution first, in its settings, if that is what you want.`
    : `This account founded ${named}, and closing it would close them with it. Delete those institutions first, in their settings, if that is what you want.`;
}

/**
 * Why the email address of an account cannot be changed, or null when it can. A parent sees their
 * children through the address on the student's record, so changing it would quietly cut them off
 * from their own children until the school edits every record.
 */
export function whyNotChangeEmail(institutionsAsParent: number): string | null {
  return institutionsAsParent === 0
    ? null
    : "You see your children through this email address, so it cannot be changed here. Ask the office to update it on their record, then sign in again.";
}

/** The institutions this person founded, by name, oldest first. */
async function foundedBy(sql: Sql, userId: string): Promise<string[]> {
  const rows = await sql<{ name: string }[]>`
    select name from workspace where user_id = ${userId} order by created_at, id`;
  return rows.map((row) => row.name);
}

export async function refuseWhileFounder(sql: Sql, userId: string): Promise<void> {
  const reason = whyNotClose(await foundedBy(sql, userId));
  if (reason)
    throw new APIError("FORBIDDEN", { message: reason, code: "ACCOUNT_FOUNDS_INSTITUTION" });
}

export async function refuseEmailChangeForParent(sql: Sql, userId: string): Promise<void> {
  const [row] = await sql<{ count: number }[]>`
    select count(*)::int as count from workspace_member
     where user_id = ${userId} and role = ${PORTAL_ROLE}`;
  const reason = whyNotChangeEmail(row?.count ?? 0);
  if (reason) throw new APIError("FORBIDDEN", { message: reason, code: "PARENT_EMAIL_FIXED" });
}
