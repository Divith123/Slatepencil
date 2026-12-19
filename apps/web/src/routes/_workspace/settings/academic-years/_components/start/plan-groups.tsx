import { useMemo } from "react";

import { IconAlignLeft, IconSchool, IconUsers } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { destinationOptions, destinationValue, readDestination, unitKey } from "../../_lib/plan";
import type { Destination, RolloverSetup, SetupUnit } from "../../_lib/types";

type Row = SetupUnit & { id: string };

const labelOf = (unit: SetupUnit) => [unit.className, unit.sectionName].filter(Boolean).join(" · ");

/** Where each group of students goes. The usual place is chosen already; any can be changed. */
export function PlanGroups({
  setup,
  moves,
  onMove,
}: {
  setup: RolloverSetup;
  moves: Readonly<Record<string, Destination>>;
  onMove: (key: string, destination: Destination) => void;
}) {
  const terms = useTerms();
  const rows = useMemo<Row[]>(
    () => setup.units.map((unit) => ({ ...unit, id: unitKey(unit) })),
    [setup.units],
  );
  const options = useMemo(() => destinationOptions(setup.classes), [setup.classes]);

  const columns = useMemo<GridColumn<Row>[]>(
    () => [
      {
        id: "from",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 200,
        primary: true,
        render: labelOf,
      },
      {
        id: "goes",
        label: "Goes to",
        icon: <IconAlignLeft />,
        width: 260,
        render: (row) =>
          options.find(
            (option) => option.value === destinationValue(moves[row.id] ?? row.destination),
          )?.label ?? "",
        editor: {
          kind: "select",
          label: "Goes to",
          value: (row) => destinationValue(moves[row.id] ?? row.destination),
          options: () => options,
          save: async (row, next) => onMove(row.id, readDestination(next ?? "repeat")),
        },
      },
      {
        id: "students",
        label: terms.person.many,
        icon: <IconUsers />,
        width: 120,
        tone: "secondary",
        render: (row) => row.students,
      },
    ],
    [moves, onMove, options, terms],
  );

  return (
    <DataGrid
      label={`Where ${lower(terms.person.many)} go`}
      storageKey="rollover-groups"
      columns={columns}
      rows={rows}
      rowName={labelOf}
      total={rows.length}
      noun={rows.length === 1 ? lower(terms.group.one) : lower(terms.group.many)}
    />
  );
}
