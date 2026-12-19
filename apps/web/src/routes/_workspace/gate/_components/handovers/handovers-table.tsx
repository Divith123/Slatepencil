import { useMemo } from "react";

import { IconClock, IconShield, IconSquareRoundedCheck, IconUser, Text } from "@repo/ui";

import type { ReleaseDto } from "@/lib/domain/gate";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { stampOf } from "@/lib/time/stamps";
import { ReleaseOutcomeTag } from "./release-outcome-tag";

/** The handovers as a table: who was collected, by whom, when, and where it stands. */
export function HandoversTable({
  releases,
  openId,
  onOpen,
}: {
  releases: ReleaseDto[];
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<ReleaseDto>[]>(
    () => [
      {
        id: "child",
        label: terms.person.one,
        icon: <IconUser />,
        width: 200,
        primary: true,
        render: (one) => <Text weight="medium">{one.studentName}</Text>,
      },
      {
        id: "class",
        label: terms.group.one,
        icon: <IconUser />,
        width: 120,
        tone: "secondary",
        render: (one) => <Text color="secondary">{one.className || "—"}</Text>,
      },
      {
        id: "to",
        label: "Collected by",
        icon: <IconShield />,
        width: 180,
        render: (one) => <Text>{one.releasedTo}</Text>,
      },
      {
        id: "at",
        label: "At",
        icon: <IconClock />,
        width: 140,
        render: (one) => <Text>{stampOf(one.at)}</Text>,
      },
      {
        id: "state",
        label: "Now",
        icon: <IconSquareRoundedCheck />,
        width: 200,
        render: (one) => <ReleaseOutcomeTag release={one} />,
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Handovers"
      storageKey="gate-handovers"
      columns={columns}
      rows={releases}
      rowName={(one) => `${one.studentName}, ${one.releasedTo}`}
      openId={openId}
      onOpen={onOpen}
      total={releases.length}
      noun={releases.length === 1 ? "handover" : "handovers"}
    />
  );
}
