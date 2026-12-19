import { Tag } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

import {
  STATUS_COLORS,
  STATUS_LABELS,
  progressOf,
  type AttendanceStatus,
  type Progress,
} from "../_lib/types";

/** One mark, in its colour. */
export function StatusTag({ status }: { status: AttendanceStatus }) {
  return (
    <Tag color={STATUS_COLORS[status]} weight="medium" overflow="keep">
      {STATUS_LABELS[status]}
    </Tag>
  );
}

const PROGRESS: Record<
  Exclude<Progress, "empty">,
  { label: string; color: "gray" | "amber" | "green" }
> = {
  none: { label: "Not taken", color: "gray" },
  partial: { label: "Part taken", color: "amber" },
  done: { label: "Taken", color: "green" },
};

/** How far a register has got. */
export function ProgressTag({ row }: { row: { students: number; marked: number } }) {
  const terms = useTerms();
  const progress = progressOf(row);
  const { label, color } =
    progress === "empty"
      ? { label: `No ${lower(terms.person.many)}`, color: "gray" as const }
      : PROGRESS[progress];
  return (
    <Tag color={color} weight="medium" overflow="keep">
      {label}
    </Tag>
  );
}

/** The share of marked days a student was there, coloured by how worrying it is. */
export function PercentTag({ percent }: { percent: number | null }) {
  if (percent === null) return null;
  const color = percent >= 90 ? "green" : percent >= 75 ? "amber" : "red";
  return (
    <Tag color={color} weight="medium" overflow="keep">
      {`${percent}%`}
    </Tag>
  );
}
