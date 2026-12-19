import { useMemo } from "react";

import type { ExportLogEntry } from "@/lib/domain/data-records";
import { IconAlignLeft, IconFingerprint, IconLayers, Section } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { useTerms } from "@/lib/institution/terms-context";
import { describeLists } from "../_lib/lists";
import { whoAndWhen } from "./log-columns";

const SORT = {
  list: (entry: ExportLogEntry) => entry.dataset,
  rows: (entry: ExportLogEntry) => entry.rowCount,
  by: (entry: ExportLogEntry) => entry.byName,
  when: (entry: ExportLogEntry) => `${entry.on} ${entry.time}`,
};

/** Who took which list and when. The check code is the start of the file's fingerprint. */
export function HistoryTab({ history }: { history: ExportLogEntry[] }) {
  const terms = useTerms();
  const info = useMemo(() => describeLists(terms), [terms]);
  const { rows, sorting } = useLocalSort(history, SORT, "-when");

  const columns = useMemo<GridColumn<ExportLogEntry>[]>(
    () => [
      {
        id: "list",
        label: "List",
        icon: <IconAlignLeft />,
        width: 140,
        primary: true,
        sortKey: "list",
        render: (entry) => info[entry.dataset].name,
      },
      {
        id: "rows",
        label: "Rows",
        icon: <IconLayers />,
        width: 64,
        tone: "secondary",
        sortKey: "rows",
        render: (entry) => entry.rowCount.toLocaleString("en-US"),
      },
      ...whoAndWhen<ExportLogEntry>("Downloaded by"),
      {
        id: "code",
        label: "Check code",
        icon: <IconFingerprint />,
        width: 130,
        tone: "tertiary",
        render: (entry) => entry.checksum.slice(0, 12),
      },
    ],
    [info],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Recent downloads"
        description="The last 25 downloads of this institution's records, newest first."
      />
      {history.length === 0 ? (
        <EmptyList
          mascot="gearbot"
          title="No downloads yet"
          description="Each download is listed here with who took it, when, and a code that identifies the file."
        />
      ) : (
        <DataGrid
          label="Downloads"
          storageKey="data-records-history"
          columns={columns}
          rows={rows}
          rowName={(entry) => info[entry.dataset].name}
          total={rows.length}
          noun={rows.length === 1 ? "download" : "downloads"}
          {...sorting}
        />
      )}
    </Section.Root>
  );
}
