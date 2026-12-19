import type { RequestStatus } from "@/lib/domain/requests";
import { Tag } from "@repo/ui";

import { STATUS_COLORS, statusLabel } from "../../_lib/presentation";

/** The pill that says how a request stands: Open, In progress, Approved and so on. */
export function RequestStatusTag({ status }: { status: RequestStatus }) {
  return (
    <Tag color={STATUS_COLORS[status]} weight="medium">
      {statusLabel(status)}
    </Tag>
  );
}
