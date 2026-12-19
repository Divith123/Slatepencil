import { Tag } from "@repo/ui";

import type { LeaveStatus } from "@/lib/domain/hostel";

const LOOK: Record<LeaveStatus, { color: "amber" | "green" | "red" | "gray"; label: string }> = {
  requested: { color: "amber", label: "Waiting" },
  approved: { color: "green", label: "Approved" },
  rejected: { color: "red", label: "Turned down" },
  cancelled: { color: "gray", label: "Called off" },
};

export const leaveStatusLabel = (status: LeaveStatus): string => LOOK[status].label;

/** Where a leave stands, in a colour that means the same thing on every screen. */
export function LeaveStatusTag({ status }: { status: LeaveStatus }) {
  const look = LOOK[status];
  return (
    <Tag color={look.color} weight="medium">
      {look.label}
    </Tag>
  );
}
