import { Tag } from "@repo/ui";

import type { ChargeStatus, DueRow } from "../_lib/types";

const CHARGE: Record<ChargeStatus, { label: string; color: "green" | "amber" | "gray" | "red" }> = {
  paid: { label: "Paid", color: "green" },
  partial: { label: "Part paid", color: "amber" },
  unpaid: { label: "Unpaid", color: "gray" },
  overdue: { label: "Overdue", color: "red" },
};

const DUE: Record<DueRow["status"], { label: string; color: "green" | "amber" | "red" }> = {
  paid: { label: "Paid", color: "green" },
  due: { label: "Due", color: "amber" },
  overdue: { label: "Overdue", color: "red" },
};

/** Where one charge stands. */
export function ChargeStatusTag({ status }: { status: ChargeStatus }) {
  const { label, color } = CHARGE[status];
  return (
    <Tag color={color} weight="medium" overflow="keep">
      {label}
    </Tag>
  );
}

/** Where a student's account stands as a whole. */
export function DueStatusTag({ status }: { status: DueRow["status"] }) {
  const { label, color } = DUE[status];
  return (
    <Tag color={color} weight="medium" overflow="keep">
      {label}
    </Tag>
  );
}
