import { useRouter } from "@/lib/nav";
import { useState } from "react";

import {
  EVENT_TYPES,
  type DeliveryDto,
  type IssuedSecretDto,
  type WebhookDto,
} from "@/lib/domain/integrations";
import { Button, Callout, Section, Text } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { usePhrase } from "@/lib/institution/terms-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { SettingsPage } from "../../../_components/settings-page";
import { removeHook, rotateSecret, switchHook, testHook } from "../../_lib/integrations-api";
import { DeliveriesSheet } from "./deliveries-sheet";
import { HookDialog } from "./hook-dialog";
import { RevealDialog } from "@/routes/_components/dialogs/reveal-dialog";
import { HookStatusTag } from "../status-tags";
import { VerifyGuide } from "./verify-guide";
import type { Member } from "@/lib/directory/members";

type Ask = "secret" | "delete" | "edit" | null;

/** One webhook: whether it is getting through, what it was sent, and what can be done to it. */
export function HookPage({
  initial,
  deliveries,
  total,
  members,
  me,
  allowInsecure,
}: {
  initial: WebhookDto;
  deliveries: DeliveryDto[];
  total: number;
  members: readonly Member[];
  me: string;
  allowInsecure: boolean;
}) {
  const router = useRouter();
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [hook, setHook] = useState(initial);
  const [sent, setSent] = useState({ rows: deliveries, total });
  const [ask, setAsk] = useState<Ask>(null);
  const [secret, setSecret] = useState<IssuedSecretDto | null>(null);
  const [tried, setTried] = useState<DeliveryDto | null>(null);
  usePageTitle(hook.name);

  const act = (work: () => Promise<void>) =>
    runBusy(async () => {
      try {
        await work();
      } catch (failure) {
        fail(failure);
      }
    });

  const test = () =>
    act(async () => {
      const result = await testHook(hook.id);
      setTried(result);
      setSent((current) => ({ rows: [result, ...current.rows], total: current.total + 1 }));
    });

  const toggle = () =>
    act(async () => setHook(await switchHook(hook.id, hook.status !== "active")));

  const replaceSecret = () =>
    act(async () => {
      const issued = await rotateSecret(hook.id);
      setHook(issued.webhook);
      setSecret(issued);
      setAsk(null);
    });

  const remove = () =>
    act(async () => {
      await removeHook(hook.id);
      router.push("/settings/integrations?tab=webhooks");
    });

  const told = hook.events.map((one) =>
    say(EVENT_TYPES.find((event) => event.id === one)?.label ?? one),
  );

  return (
    <SettingsPage title={hook.name} description={`Sent to ${new URL(hook.url).host}.`}>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <HookStatusTag status={hook.status} />
        <Text color="tertiary">
          Owned by {hook.owner?.name ?? "no one"}. Signing secret ends …{hook.secretHint}
          {hook.secretRotatedAt ? `, replaced ${relativeTime(hook.secretRotatedAt)}` : ""}.
        </Text>
      </div>
      <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
        <Button loading={busy} onClick={() => void test()}>
          Send a test
        </Button>
        <Button loading={busy} onClick={() => void toggle()}>
          {hook.status === "active" ? "Pause" : "Start"}
        </Button>
        <Button onClick={() => setAsk("edit")}>Edit</Button>
        <Button onClick={() => setAsk("secret")}>Replace secret</Button>
        <Button color="danger" onClick={() => setAsk("delete")}>
          Delete
        </Button>
      </div>
      {hook.status === "attention" ? (
        <Callout
          variant="error"
          width="full"
          title="This webhook was stopped"
          description={`${hook.pausedReason} Nothing is sent until you start it again. Send a test to see whether the receiver is back.`}
        />
      ) : null}
      {tried ? (
        <Callout
          variant={tried.status === "delivered" ? "success" : "error"}
          width="full"
          title={
            tried.status === "delivered" ? "The test got through" : "The test did not get through"
          }
          description={
            tried.status === "delivered"
              ? `The receiver answered ${tried.responseStatus}. Check that it accepted the signature.`
              : tried.error
          }
          onClose={() => setTried(null)}
        />
      ) : null}
      <StatStrip
        stats={[
          { label: "Delivered, last 7 days", value: String(hook.delivered7d) },
          { label: "Failed", value: String(hook.failed7d) },
          {
            label: "Got through",
            value: hook.successRate === null ? "None sent" : `${hook.successRate}%`,
          },
          {
            label: "Last sent",
            value: hook.lastDeliveryAt ? relativeTime(hook.lastDeliveryAt) : "Never",
          },
        ]}
      />
      <Section.Root>
        <Section.Header title="Told about" description={told.join(" · ")} />
      </Section.Root>
      <DeliveriesSheet
        hookId={hook.id}
        active={hook.status === "active"}
        rows={sent.rows}
        total={sent.total}
        onChange={(rows, count) => setSent({ rows, total: count })}
      />
      <VerifyGuide />
      <HookDialog
        open={ask === "edit"}
        hook={hook}
        members={members}
        me={me}
        allowInsecure={allowInsecure}
        onClose={() => setAsk(null)}
        onMade={() => setAsk(null)}
        onSaved={(next) => {
          setHook(next);
          setAsk(null);
        }}
      />
      <ConfirmDialog
        open={ask === "secret"}
        title="Replace the signing secret?"
        confirmLabel="Replace secret"
        busy={busy}
        onCancel={() => setAsk(null)}
        onConfirm={() => void replaceSecret()}
        body="You get a new secret to give to the receiver. Messages are signed with both for 24 hours, so nothing is refused while it is switched over."
      />
      <ConfirmDialog
        open={ask === "delete"}
        tone="danger"
        title={`Delete ${hook.name}?`}
        confirmLabel="Delete"
        busy={busy}
        onCancel={() => setAsk(null)}
        onConfirm={() => void remove()}
        body="Nothing more is sent to it, and its list of deliveries goes too. The record of who changed it stays in Activity."
      />
      <RevealDialog
        open={secret !== null}
        title="Your new signing secret"
        what="signing secret"
        value={secret?.secret ?? ""}
        note="Give it to whoever looks after the receiver. The old one still signs for 24 hours."
        onClose={() => setSecret(null)}
      />
    </SettingsPage>
  );
}
