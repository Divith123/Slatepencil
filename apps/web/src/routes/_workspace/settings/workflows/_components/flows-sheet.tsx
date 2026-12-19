import { useRouter } from "@/lib/nav";
import { useMemo, useState } from "react";

import type { FlowDto } from "@/lib/domain/workflows";
import { IconAlignLeft, IconClock, IconTarget, IconUsersGroup, Section, Tag, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { plural } from "@/lib/format/plural";
import { relativeTime } from "@/lib/time/dates";
import { NewFlowDialog } from "./new-flow-dialog";

/** The flows the institution has defined, switched on or paused, and a way to define another. */
export function FlowsSheet({ flows }: { flows: FlowDto[] }) {
  const router = useRouter();
  const [creating, setCreating] = useState(false);

  const columns = useMemo<GridColumn<FlowDto>[]>(
    () => [
      {
        id: "name",
        label: "Flow",
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (row) => row.name,
      },
      {
        id: "state",
        label: "State",
        icon: <IconTarget />,
        width: 140,
        render: (row) => (
          <Tag color={row.active ? "green" : "gray"} weight="medium">
            {row.active ? "Switched on" : "Paused"}
          </Tag>
        ),
      },
      {
        id: "steps",
        label: "Steps",
        icon: <IconUsersGroup />,
        width: 280,
        tone: "secondary",
        render: (row) => row.steps.map((step) => step.name).join(" → "),
      },
      {
        id: "escalates",
        label: "Escalates",
        icon: <IconClock />,
        width: 150,
        tone: "secondary",
        render: (row) =>
          row.escalateAfterHours === null
            ? "Never"
            : `After ${plural(row.escalateAfterHours, "hour")}`,
      },
      {
        id: "requests",
        label: "Requests",
        icon: <IconUsersGroup />,
        width: 160,
        tone: "secondary",
        render: (row) => (row.cases === 0 ? "None yet" : `${row.cases} (${row.pending} waiting)`),
      },
      {
        id: "changed",
        label: "Changed",
        icon: <IconClock />,
        width: 120,
        tone: "secondary",
        render: (row) => relativeTime(row.updatedAt),
      },
    ],
    [],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Flows"
        description="A flow is a process that needs a sign-off. A request keeps the route it started on, so changing a flow never moves one that is running."
        adornment={<NewRecordButton label="New flow" onClick={() => setCreating(true)} />}
      />
      {flows.length === 0 ? (
        <EmptyList
          mascot="gearbot"
          title="No flows yet"
          description="Define who must approve a trip, a purchase or an exception, and what happens when they take too long. Try it before you switch it on."
          actions={[{ label: "New flow", onClick: () => setCreating(true) }]}
        />
      ) : (
        <>
          <DataGrid
            label="Flows"
            storageKey="workflow-flows"
            columns={columns}
            rows={flows}
            rowName={(row) => row.name}
            onOpen={(id) => router.push(`/settings/workflows/${id}`)}
            total={flows.length}
            noun={flows.length === 1 ? "flow" : "flows"}
          />
          <Text color="tertiary">
            A new flow is paused. Try it, then switch it on so people can start requests on it.
          </Text>
        </>
      )}
      <NewFlowDialog
        open={creating}
        onClose={() => setCreating(false)}
        onCreated={(flow) => router.push(`/settings/workflows/${flow.id}`)}
      />
    </Section.Root>
  );
}
