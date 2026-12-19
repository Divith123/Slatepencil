import { useRouter } from "@/lib/nav";
import { useMemo, useState } from "react";

import type { IssuedSecretDto, WebhookDto } from "@/lib/domain/integrations";
import { IconAlignLeft, IconClock, IconLink, IconTarget, IconUser, Section, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { relativeTime } from "@/lib/time/dates";
import { HookDialog } from "./hook-dialog";
import { RevealDialog } from "@/routes/_components/dialogs/reveal-dialog";
import { HookStatusTag } from "../status-tags";
import type { Member } from "@/lib/directory/members";

/** The webhooks: where each one goes, whether it is getting through, and a way to add another. */
export function HooksSheet({
  initial,
  members,
  me,
  allowInsecure,
}: {
  initial: WebhookDto[];
  members: readonly Member[];
  me: string;
  allowInsecure: boolean;
}) {
  const router = useRouter();
  const [adding, setAdding] = useState(false);
  const [shown, setShown] = useState<IssuedSecretDto | null>(null);

  const columns = useMemo<GridColumn<WebhookDto>[]>(
    () => [
      {
        id: "name",
        label: "Webhook",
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
        render: (row) => <HookStatusTag status={row.status} />,
      },
      {
        id: "to",
        label: "Sent to",
        icon: <IconLink />,
        width: 240,
        tone: "secondary",
        render: (row) => new URL(row.url).host,
      },
      {
        id: "rate",
        label: "Got through, last 7 days",
        icon: <IconTarget />,
        width: 200,
        tone: "secondary",
        render: (row) =>
          row.successRate === null
            ? "Nothing sent"
            : `${row.successRate}% of ${row.delivered7d + row.failed7d}`,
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
        id: "last",
        label: "Last sent",
        icon: <IconClock />,
        width: 130,
        tone: "secondary",
        render: (row) => (row.lastDeliveryAt ? relativeTime(row.lastDeliveryAt) : "Never"),
      },
    ],
    [],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Webhooks"
        description="Tell another system the moment something happens. A message that is not received is tried again, and a webhook that keeps failing is stopped and its owner told."
        adornment={<NewRecordButton label="New webhook" onClick={() => setAdding(true)} />}
      />
      {initial.length === 0 ? (
        <EmptyList
          mascot="gearbot"
          title="No webhooks yet"
          description="Add one to tell an accounts system about a payment, or a learning platform about a new arrival, as it happens instead of on a schedule."
          actions={[{ label: "New webhook", onClick: () => setAdding(true) }]}
        />
      ) : (
        <>
          <DataGrid
            label="Webhooks"
            storageKey="integration-hooks"
            columns={columns}
            rows={initial}
            rowName={(row) => row.name}
            onOpen={(id) => router.push(`/settings/integrations/webhooks/${id}`)}
            total={initial.length}
            noun={initial.length === 1 ? "webhook" : "webhooks"}
          />
          <Text color="tertiary">
            What happens while a webhook is paused or stopped is not sent later. Read the roster to
            catch up.
          </Text>
        </>
      )}
      <HookDialog
        open={adding}
        hook={null}
        members={members}
        me={me}
        allowInsecure={allowInsecure}
        onClose={() => setAdding(false)}
        onMade={(issued) => {
          setAdding(false);
          setShown(issued);
        }}
        onSaved={() => setAdding(false)}
      />
      <RevealDialog
        open={shown !== null}
        title="Your signing secret"
        what="signing secret"
        value={shown?.secret ?? ""}
        note={`Give it to whoever sets up ${shown?.webhook.name ?? "the receiver"}. They use it to check that a message really came from here.`}
        onClose={() => {
          const id = shown?.webhook.id;
          setShown(null);
          if (id) router.push(`/settings/integrations/webhooks/${id}`);
        }}
      />
    </Section.Root>
  );
}
