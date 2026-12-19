import { Tag } from "@repo/ui";

import { STATUS_LABELS } from "../_lib/format";
import type { ExamStatus } from "../_lib/types";

/** Whether the families can see the results yet. */
export function ExamStatusTag({ status }: { status: ExamStatus }) {
  return (
    <Tag color={status === "published" ? "green" : "gray"} weight="medium">
      {STATUS_LABELS[status]}
    </Tag>
  );
}
