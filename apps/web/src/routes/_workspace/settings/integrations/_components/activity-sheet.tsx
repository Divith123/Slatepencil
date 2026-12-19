import { useMemo } from "react";

import type { AuditDto } from "@/lib/domain/integrations";
import { IconAlignLeft, IconClock, IconUser, Section } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { relativeTime } from "@/lib/time/dates";

const ACTION: Record<string, string> = {
  "key.created": "Made a key",
  "key.updated": "Changed a key",
  "key.rotated": "Replaced a key",
  "key.revoked": "Revoked a key",
  "webhook.created": "Added a webhook",
  "webhook.updated": "Changed a webhook",
  "webhook.secret_rotated": "Replaced a signing secret",
  "webhook.paused": "Paused a webhook",
  "webhook.resumed": "Started a webhook again",
  "webhook.deleted": "Deleted a webhook",
  "webhook.tested": "Sent a test",
  "webhook.resent": "Sent a delivery again",
};

/** Everything done to keys and webhooks, newest first, and by whom. It is never edited. */
export function ActivitySheet({ entries }: { entries: AuditDto[] }) {
  const columns = useMemo<GridColumn<AuditDto>[]>(
    () => [
      {
        id: "what",
        label: "What was done",
        icon: <IconAlignLeft />,
        width: 230,
        primary: true,
        render: (row) => ACTION[row.action] ?? row.action,
      },
      {
        id: "on",
        label: "To",
        icon: <IconAlignLeft />,
        width: 220,
        render: (row) => row.subjectName,
      },
      {
        id: "by",
        label: "By",
        icon: <IconUser />,
        width: 180,
        tone: "secondary",
        render: (row) => row.actorName,
      },
      {
        id: "note",
        label: "Detail",
        icon: <IconAlignLeft />,
        width: 320,
        tone: "secondary",
        render: (row) => row.detail,
      },
      {
        id: "at",
        label: "When",
        icon: <IconClock />,
        width: 130,
        tone: "secondary",
        render: (row) => relativeTime(row.at),
      },
    ],
    [],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Activity"
        description="Every key and webhook change, with who made it. A key itself is never written here."
      />
      {entries.length === 0 ? (
        <EmptyList
          mascot="gearbot"
          title="Nothing yet"
          description="Changes to keys and webhooks will appear here."
        />
      ) : (
        <DataGrid
          label="Activity"
          storageKey="integration-activity"
          columns={columns}
          rows={entries}
          rowName={(row) => row.subjectName}
          total={entries.length}
          noun={entries.length === 1 ? "change" : "changes"}
        />
      )}
    </Section.Root>
  );
}
