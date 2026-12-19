import { OfflineNotAllowedError } from "./errors";

/* What a device may do without the server. Reading
   cached records and queuing an intent are both policy decisions; none of them is authority. The
   server re-checks everything on replay. */

const OFFLINE_KINDS = [
  "attendance.mark.batch.v1",
  "notice.acknowledge.v1",
  "homework.submission.draft.v1",
  "applicant.checklist.update.v1",
  "leave.request.draft.v1",
  "gate.evidence.v1",
] as const;

export type OfflineKind = (typeof OFFLINE_KINDS)[number];

/** Never queued, however a screen asks: money, payroll, refunds, published grades, scholarships,
 *  safeguarding and medical records. A draft of an approval is kept as a draft, not as an operation. */
const NEVER = [
  "fees.",
  "payment.",
  "refund.",
  "payroll.",
  "ledger.",
  "grade.",
  "exam.publish",
  "scholarship.",
  "safeguarding.",
  "medical.",
];

export function isOfflineAllowed(kind: string): kind is OfflineKind {
  if (NEVER.some((stem) => kind.startsWith(stem))) return false;
  return (OFFLINE_KINDS as readonly string[]).includes(kind);
}

export function assertOfflineAllowed(kind: string): asserts kind is OfflineKind {
  if (!isOfflineAllowed(kind)) throw new OfflineNotAllowedError(kind);
}

/** The views a device may hold, and what each is cached for. */
export const VIEWS = ["attendance.roster", "notices", "guardian.children"] as const;
export type ViewName = (typeof VIEWS)[number];
