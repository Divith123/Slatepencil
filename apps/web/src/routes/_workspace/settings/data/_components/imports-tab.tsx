import { useMemo } from "react";

import type { ImportLogEntry } from "@/lib/domain/data-records";
import {
  IconAlertTriangle,
  IconAlignLeft,
  IconCheck,
  IconLayers,
  IconPlus,
  Section,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { useTerms } from "@/lib/institution/terms-context";
import { describeImports } from "../_lib/lists";
import { whoAndWhen } from "./log-columns";

const SORT = {
  kind: (entry: ImportLogEntry) => entry.kind,
  rows: (entry: ImportLogEntry) => entry.rowCount,
  added: (entry: ImportLogEntry) => entry.created,
  by: (entry: ImportLogEntry) => entry.byName,
  when: (entry: ImportLogEntry) => `${entry.on} ${entry.time}`,
};

const counted = (count: number) => count.toLocaleString("en-US");

/** Every spreadsheet import that added records: what it was, what it added, who and when. */
export function ImportsTab({ imports }: { imports: ImportLogEntry[] }) {
  const terms = useTerms();
  const names = useMemo(() => describeImports(terms), [terms]);
  const { rows, sorting } = useLocalSort(imports, SORT, "-when");

  const columns = useMemo<GridColumn<ImportLogEntry>[]>(
    () => [
      {
        id: "kind",
        label: "Import",
        icon: <IconAlignLeft />,
        width: 150,
        primary: true,
        sortKey: "kind",
        render: (entry) => names[entry.kind],
      },
      {
        id: "rows",
        label: "Rows",
        icon: <IconLayers />,
        width: 72,
        tone: "secondary",
        sortKey: "rows",
        render: (entry) => counted(entry.rowCount),
      },
      {
        id: "added",
        label: "Added",
        icon: <IconPlus />,
        width: 80,
        sortKey: "added",
        render: (entry) => counted(entry.created),
      },
      {
        id: "there",
        label: "Already here",
        icon: <IconCheck />,
        width: 110,
        tone: "secondary",
        render: (entry) => counted(entry.alreadyThere),
      },
      {
        id: "left",
        label: "Left out",
        icon: <IconAlertTriangle />,
        width: 90,
        tone: "secondary",
        render: (entry) => counted(entry.leftOut),
      },
      ...whoAndWhen<ImportLogEntry>("Imported by"),
    ],
    [names],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Recent imports"
        description="The last 25 spreadsheet imports that added records, newest first. A file brings back records; payments, receipts and loans come back only from a database backup."
      />
      {imports.length === 0 ? (
        <EmptyList
          mascot="gearbot"
          title="No imports yet"
          description="Each import that adds records is listed here with what it added, what was already here and what was left out."
        />
      ) : (
        <DataGrid
          label="Imports"
          storageKey="data-records-imports"
          columns={columns}
          rows={rows}
          rowName={(entry) => names[entry.kind]}
          total={rows.length}
          noun={rows.length === 1 ? "import" : "imports"}
          {...sorting}
        />
      )}
    </Section.Root>
  );
}
