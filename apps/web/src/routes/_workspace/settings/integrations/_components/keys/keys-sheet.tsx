import { useMemo, useState } from "react";

import type { ClientDto, IssuedKeyDto } from "@/lib/domain/integrations";
import {
  IconAlignLeft,
  IconClock,
  IconEye,
  IconKey,
  IconTarget,
  IconUser,
  Section,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { formatDay, relativeTime } from "@/lib/time/dates";
import { scopeText } from "../../_lib/labels";
import { KeyActions } from "./key-actions";
import { KeyDialog } from "./key-dialog";
import { KeyStatusTag } from "../status-tags";
import { RevealDialog } from "@/routes/_components/dialogs/reveal-dialog";
import { UsageGuide } from "./usage-guide";
import type { Member } from "@/lib/directory/members";

/** The keys other systems read with: made, changed, replaced and revoked here, and never shown twice. */
export function KeysSheet({
  initial,
  members,
  me,
  apiBase,
}: {
  initial: ClientDto[];
  members: readonly Member[];
  me: string;
  apiBase: string;
}) {
  const say = usePhrase();
  const [keys, setKeys] = useState(initial);
  const [editing, setEditing] = useState<ClientDto | "new" | null>(null);
  const [shown, setShown] = useState<IssuedKeyDto | null>(null);

  const put = (client: ClientDto) =>
    setKeys((current) =>
      current.some((one) => one.id === client.id)
        ? current.map((one) => (one.id === client.id ? client : one))
        : [client, ...current],
    );
  const issue = (issued: IssuedKeyDto) => {
    put(issued.client);
    setShown(issued);
    setEditing(null);
  };
  const open = typeof editing === "object" && editing !== null ? editing : null;

  const columns = useMemo<GridColumn<ClientDto>[]>(
    () => [
      {
        id: "name",
        label: "Key",
        icon: <IconAlignLeft />,
        width: 240,
        primary: true,
        render: (row) => row.name,
      },
      {
        id: "state",
        label: "State",
        icon: <IconTarget />,
        width: 120,
        render: (row) => <KeyStatusTag status={row.status} />,
      },
      {
        id: "reads",
        label: "May read",
        icon: <IconEye />,
        width: 300,
        tone: "secondary",
        render: (row) => row.scopes.map((one) => say(scopeText(one).label)).join(", "),
      },
      {
        id: "key",
        label: "Starts with",
        icon: <IconKey />,
        width: 130,
        tone: "secondary",
        render: (row) => `${row.keyPrefix}…`,
      },
      {
        id: "owner",
        label: "Owner",
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (row) => row.owner?.name ?? "No one",
      },
      {
        id: "used",
        label: "Last used",
        icon: <IconClock />,
        width: 130,
        tone: "secondary",
        render: (row) => (row.lastUsedAt ? relativeTime(row.lastUsedAt) : "Never"),
      },
      {
        id: "ends",
        label: "Works until",
        icon: <IconClock />,
        width: 140,
        tone: "secondary",
        render: (row) => (row.expiresOn ? formatDay(row.expiresOn) : "No end"),
      },
    ],
    [say],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Keys"
        description="Each key belongs to one system and reads only what you allow. A key is shown once, when it is made."
        adornment={<NewRecordButton label="New key" onClick={() => setEditing("new")} />}
      />
      {keys.length === 0 ? (
        <EmptyList
          mascot="gearbot"
          title="No keys yet"
          description="Make a key for each system that needs to read your records, such as a library or learning platform. Give each its own, so you can end one without touching the rest."
          actions={[{ label: "New key", onClick: () => setEditing("new") }]}
        />
      ) : (
        <DataGrid
          label="Keys"
          storageKey="integration-keys"
          columns={columns}
          rows={keys}
          rowName={(row) => row.name}
          onOpen={(id) => setEditing(keys.find((one) => one.id === id) ?? null)}
          total={keys.length}
          noun={keys.length === 1 ? "key" : "keys"}
        />
      )}
      {keys.some((one) => one.previousKeyUntil) ? (
        <Text color="tertiary">
          A key that was just replaced keeps working for a day beside the new one.
        </Text>
      ) : null}
      <UsageGuide apiBase={apiBase} />
      <KeyDialog
        open={editing !== null}
        client={open}
        members={members}
        me={me}
        onClose={() => setEditing(null)}
        onIssued={issue}
        onSaved={(client) => {
          put(client);
          setEditing(null);
        }}
      >
        {open ? (
          <KeyActions
            client={open}
            onReplaced={issue}
            onRevoked={(client) => {
              put(client);
              setEditing(null);
            }}
          />
        ) : null}
      </KeyDialog>
      <RevealDialog
        open={shown !== null}
        title={shown?.client.rotatedAt ? "Your new key" : "Your key is ready"}
        what="key"
        value={shown?.key ?? ""}
        note={`Give it to whoever sets up ${shown?.client.name ?? "the system"}. They send it with every request.`}
        onClose={() => setShown(null)}
      />
    </Section.Root>
  );
}
