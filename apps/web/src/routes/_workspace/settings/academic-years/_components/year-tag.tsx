import { Tag } from "@repo/ui";

import { YEAR_COLORS, YEAR_LABELS } from "../_lib/format";
import type { YearStatus } from "../_lib/types";

/** Whether a year is running, still to come, or closed. */
export function YearTag({ status }: { status: YearStatus }) {
  return (
    <Tag color={YEAR_COLORS[status]} weight="medium">
      {YEAR_LABELS[status]}
    </Tag>
  );
}
