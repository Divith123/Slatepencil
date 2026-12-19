import { useMemo } from "react";

import type { SecurityEventEntry } from "@/lib/domain/security";
import { IconAlignLeft, IconCalendarTime, Section } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { formatDay } from "@/lib/time/dates";

const SORT = {
  change: (entry: SecurityEventEntry) => `${entry.byName} ${entry.summary}`,
  when: (entry: SecurityEventEntry) => `${entry.on} ${entry.time}`,
};

/** Who changed who can get into the institution, newest first. Only those who may see security read it. */
export function ActivityTab({ events }: { events: SecurityEventEntry[] }) {
  const { rows, sorting } = useLocalSort(events, SORT, "-when");

  const columns = useMemo<GridColumn<SecurityEventEntry>[]>(
    () => [
      {
        id: "change",
        label: "Change",
        icon: <IconAlignLeft />,
        width: 460,
        primary: true,
        sortKey: "change",
        render: (entry) => `${entry.byName} ${entry.summary}`,
      },
      {
        id: "when",
        label: "When",
        icon: <IconCalendarTime />,
        width: 150,
        tone: "secondary",
        sortKey: "when",
        render: (entry) => `${formatDay(entry.on)}, ${entry.time}`,
      },
    ],
    [],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Access changes"
        description="Who joined, left or changed role, and which invitations were sent or withdrawn. The last 50 changes, newest first."
      />
      {events.length === 0 ? (
        <EmptyList
          mascot="knight"
          title="No changes yet"
          description="Role changes, removals and invitations are recorded here as they happen."
        />
      ) : (
        <DataGrid
          label="Access changes"
          storageKey="settings-activity"
          columns={columns}
          rows={rows}
          rowName={(entry) => `${entry.byName} ${entry.summary}`}
          total={rows.length}
          noun={rows.length === 1 ? "change" : "changes"}
          {...sorting}
        />
      )}
    </Section.Root>
  );
}
