import { LOAN_STATUS_COLORS, LOAN_STATUS_LABELS } from "../_lib/types";
import { Tag } from "@repo/ui";

import type { LoanStatus } from "../_lib/types";

/** The pill that says how a loan stands: Out, Late or Back. */
export function LoanStatusTag({ status }: { status: LoanStatus }) {
  return (
    <Tag color={LOAN_STATUS_COLORS[status]} weight="medium">
      {LOAN_STATUS_LABELS[status]}
    </Tag>
  );
}
