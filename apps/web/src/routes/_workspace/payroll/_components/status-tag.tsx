import { Status } from "@repo/ui";

import type { LeaveStatus, PayRunStatus, ReimbursementStatus } from "@/lib/domain/payroll";
import {
  CLAIM_STATUS_COLORS,
  CLAIM_STATUS_LABELS,
  LEAVE_STATUS_COLORS,
  LEAVE_STATUS_LABELS,
  RUN_STATUS_COLORS,
  RUN_STATUS_LABELS,
} from "../_lib/types";

/** The state of a leave ask. */
export function LeaveStatusTag({ status }: { status: LeaveStatus }) {
  return <Status color={LEAVE_STATUS_COLORS[status]}>{LEAVE_STATUS_LABELS[status]}</Status>;
}

/** The state of a pay run. */
export function RunStatusTag({ status }: { status: PayRunStatus }) {
  return <Status color={RUN_STATUS_COLORS[status]}>{RUN_STATUS_LABELS[status]}</Status>;
}

/** The state of a reimbursement claim. */
export function ClaimStatusTag({ status }: { status: ReimbursementStatus }) {
  return <Status color={CLAIM_STATUS_COLORS[status]}>{CLAIM_STATUS_LABELS[status]}</Status>;
}
