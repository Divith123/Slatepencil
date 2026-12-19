import { useMemo } from "react";

import {
  Avatar,
  IconAlignLeft,
  IconCalendarX,
  IconCheck,
  IconClock,
  IconLayers,
  IconTag,
  IconUser,
  IconUsers,
  IconX,
  OverflowingTextWithTooltip,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { OverviewRow } from "../../_lib/types";
import { ProgressTag } from "../status-tags";

const count = (value: number) => (value > 0 ? value : "");

type Register = OverviewRow & { id: string };

/** The registers of a day, one row each. */
export function OverviewTable({
  rows,
  openKey,
  onOpen,
}: {
  rows: OverviewRow[];
  openKey: string | null;
  onOpen: (row: OverviewRow) => void;
}) {
  const terms = useTerms();
  const registers = useMemo<Register[]>(() => rows.map((row) => ({ ...row, id: row.key })), [rows]);

  const columns = useMemo<GridColumn<Register>[]>(
    () => [
      {
        id: "group",
        label: terms.group.one,
        icon: <IconAlignLeft />,
        width: 250,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.className} />,
      },
      {
        id: "section",
        label: terms.section.one,
        icon: <IconLayers />,
        width: 190,
        tone: (row) => (row.sectionName ? "primary" : "tertiary"),
        render: (row) => row.sectionName ?? `No ${lower(terms.section.one)}`,
      },
      {
        id: "lead",
        label: terms.lead.one,
        icon: <IconUser />,
        width: 190,
        render: (row) =>
          row.classTeacher ? (
            <>
              <Avatar
                colorSeed={row.classTeacher.id}
                name={row.classTeacher.name}
                src={row.classTeacher.image}
                shape="circle"
                size="sm"
              />
              <OverflowingTextWithTooltip text={row.classTeacher.name} />
            </>
          ) : null,
      },
      {
        id: "people",
        label: terms.person.many,
        icon: <IconUsers />,
        width: 120,
        tone: "secondary",
        render: (row) => row.students,
      },
      {
        id: "present",
        label: "Present",
        icon: <IconCheck />,
        width: 100,
        render: (row) => count(row.present),
      },
      {
        id: "absent",
        label: "Absent",
        icon: <IconX />,
        width: 100,
        render: (row) => count(row.absent),
      },
      {
        id: "late",
        label: "Late",
        icon: <IconClock />,
        width: 90,
        render: (row) => count(row.late),
      },
      {
        id: "leave",
        label: "Leave",
        icon: <IconCalendarX />,
        width: 90,
        render: (row) => count(row.leave),
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 130,
        render: (row) => <ProgressTag row={row} />,
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Registers"
      storageKey="attendance-registers"
      columns={columns}
      rows={registers}
      rowName={(row) => `${row.className}${row.sectionName ? ` ${row.sectionName}` : ""}`}
      openId={openKey}
      onOpen={(id) => {
        const row = rows.find((item) => item.key === id);
        if (row) onOpen(row);
      }}
      total={rows.length}
      noun="registers"
    />
  );
}
