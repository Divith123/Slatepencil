import type {
  AuditDto,
  ClientDto,
  IntegrationsOverviewDto,
  WebhookDto,
} from "@/lib/domain/integrations";

import { Callout, Heading, IconClock, IconKey, IconSend, Text } from "@repo/ui";

import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { TabbedPage } from "../../_components/tabbed-page";
import { ActivitySheet } from "./activity-sheet";
import { HooksSheet } from "./webhooks/hooks-sheet";
import { KeysSheet } from "./keys/keys-sheet";
import type { Member } from "@/lib/directory/members";

const TABS = [
  { id: "keys", label: "Keys", icon: IconKey },
  { id: "webhooks", label: "Webhooks", icon: IconSend },
  { id: "activity", label: "Activity", icon: IconClock },
];

/** Settings -> Integrations: the keys other systems read with, the webhooks they are told through, and what was done. */
export function IntegrationsView({
  overview,
  clients,
  hooks,
  audit,
  members,
  me,
  initialTab,
}: {
  overview: IntegrationsOverviewDto;
  clients: ClientDto[];
  hooks: WebhookDto[];
  audit: AuditDto[];
  members: readonly Member[];
  me: string;
  initialTab?: string;
}) {
  return (
    <TabbedPage
      label="Integrations"
      tabs={TABS}
      initialTab={initialTab}
      lead={
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
            <Heading level={1} size="lg">
              Integrations
            </Heading>
            <Text color="secondary">
              Let other systems read your records with a key, and tell them what happens with a
              signed webhook.
            </Text>
          </div>
          <StatStrip
            stats={[
              { label: "Keys in use", value: String(overview.activeClients) },
              { label: "Webhooks", value: String(overview.endpoints) },
              {
                label: "Got through, last 7 days",
                value: overview.successRate === null ? "None sent" : `${overview.successRate}%`,
                hint: overview.failed7d > 0 ? `${overview.failed7d} failed` : undefined,
              },
              { label: "Need a look", value: String(overview.needAttention) },
            ]}
          />
          {overview.needAttention > 0 ? (
            <Callout
              variant="error"
              width="full"
              title={`${overview.needAttention === 1 ? "A webhook was" : `${overview.needAttention} webhooks were`} stopped`}
              description="They kept failing, so nothing is being sent. Open them to see why, fix the receiver and start them again."
            />
          ) : null}
        </div>
      }
    >
      {(tab) =>
        tab === "webhooks" ? (
          <HooksSheet
            initial={hooks}
            members={members}
            me={me}
            allowInsecure={overview.allowInsecure}
          />
        ) : tab === "activity" ? (
          <ActivitySheet entries={audit} />
        ) : (
          <KeysSheet initial={clients} members={members} me={me} apiBase={overview.apiBase} />
        )
      }
    </TabbedPage>
  );
}
