import { IconPhone, IconTag, IconUser, OverflowingTextWithTooltip } from "@repo/ui";

import type { GridColumn, GridEditor } from "@/routes/_components/data-grid/grid-types";
import type { ApplicantInput } from "../_lib/admissions-api";
import { SOURCES, SOURCE_LABELS } from "../_lib/format";
import type { ApplicantSource } from "../_lib/types";

interface ContactRow {
  guardianName: string;
  phone: string;
  source: ApplicantSource;
}

export type TextEditor<Row> = (
  label: string,
  read: (row: Row) => string,
  key: keyof ApplicantInput,
  type?: "tel" | "email",
) => GridEditor<Row> | undefined;

export function guardianPhoneColumns<Row extends ContactRow>(
  guardianLabel: string,
  text: TextEditor<Row>,
): GridColumn<Row>[] {
  return [
    {
      id: "guardian",
      label: guardianLabel,
      icon: <IconUser />,
      width: 160,
      tone: "secondary",
      render: (row) => <OverflowingTextWithTooltip text={row.guardianName} />,
      editor: text(guardianLabel, (row) => row.guardianName, "guardianName"),
    },
    {
      id: "phone",
      label: "Phone",
      icon: <IconPhone />,
      width: 150,
      tone: "secondary",
      sortKey: "phone",
      render: (row) => row.phone,
      editor: text("Phone", (row) => row.phone, "phone", "tel"),
    },
  ];
}

export function sourceColumn<Row extends ContactRow>(
  editable: <T>(editor: T) => T | undefined,
  change: (row: Row, input: ApplicantInput) => Promise<void>,
): GridColumn<Row> {
  return {
    id: "source",
    label: "Source",
    icon: <IconTag />,
    width: 130,
    sortKey: "source",
    render: (row) => SOURCE_LABELS[row.source],
    editor: editable({
      kind: "select" as const,
      label: "How they found us",
      value: (row: Row) => row.source,
      options: () => SOURCES.map((value) => ({ value, label: SOURCE_LABELS[value] })),
      save: async (row: Row, next: string | null) => {
        if (next !== null) await change(row, { source: next as ApplicantSource });
      },
    }),
  };
}
