/**
 * What the API and the web app agree on for the security log: the changes to who can get into an
 * institution, and how one of them is shown.
 */

/** The kinds of change the log records, in the order the filters list them. */
export const SECURITY_EVENT_KINDS = [
  "member.joined",
  "member.role-changed",
  "member.removed",
  "invitation.sent",
  "invitation.resent",
  "invitation.withdrawn",
  "portal.access-removed",
] as const;

type SecurityEventKind = (typeof SECURITY_EVENT_KINDS)[number];

/** One change, as the log shows it. The summary reads after the name: "changed Asha's role…". */
export interface SecurityEventEntry {
  id: string;
  kind: SecurityEventKind;
  summary: string;
  byName: string;
  /** The date it happened on in the institution's time zone, `YYYY-MM-DD`. */
  on: string;
  /** The time of day there, `HH:MM`. */
  time: string;
}

/** The most entries one request returns. Older entries stay in the database. */
export const SECURITY_LOG_LIMIT = 50;
