import { IconBook, IconCalendar } from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { relativeTime } from "@/lib/time/dates";

/** The column that names the subject a row belongs to. */
export const subjectColumn = <Row extends { subjectName: string }>(
  label: string,
): GridColumn<Row> => ({
  id: "subject",
  label,
  icon: <IconBook />,
  width: 160,
  tone: "secondary",
  render: (row) => row.subjectName,
});

/** The column that says how long ago a row changed. */
export const changedColumn = <Row extends { updatedAt: string }>(): GridColumn<Row> => ({
  id: "changed",
  label: "Changed",
  icon: <IconCalendar />,
  width: 120,
  tone: "secondary",
  render: (row) => relativeTime(row.updatedAt),
});
