import { useState } from "react";

import { formatMoney } from "@/lib/domain/money";
import { WORKFLOW_LIMITS, type CaseDetailDto } from "@/lib/domain/workflows";
import {
  Button,
  IconBank,
  IconCalendar,
  IconCheck,
  IconClock,
  IconFile,
  IconUser,
  IconUsersGroup,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { NoteDialog } from "@/routes/_components/dialogs/note-dialog";
import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { CaseStateTag, stepLine } from "@/routes/_components/workflows/case-state";
import {
  cancelApproval,
  decideApproval,
  handOver,
  startOver,
} from "@/routes/_components/workflows/approvals-api";
import { usePageTitle } from "@/lib/shell/page-title";
import { useFormatDate } from "@/lib/time/date-format-context";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { ApprovalHistory } from "./approval-history";
import { HandoverDialog } from "./handover-dialog";
import type { Member } from "@/lib/directory/members";

type Asking = "approve" | "reject" | "cancel" | "handover" | "retry" | null;

/**
 * One request: where it stands and who it waits on at the left, what was asked and the route it
 * takes in the middle, and its history. Each person sees only the moves they may make.
 */
export function ApprovalPage({
  initial,
  members,
  currency,
  initialTab,
}: {
  initial: CaseDetailDto;
  /** The team, for handing a step on; empty for someone who may not. */
  members: readonly Member[];
  currency: string;
  initialTab?: string;
}) {
  const fail = useFailureToast();
  const formatDate = useFormatDate();
  const [busy, runBusy] = useBusy();
  const [one, setOne] = useState(initial);
  const [asking, setAsking] = useState<Asking>(null);
  usePageTitle(one.title);

  const pending = one.state === "pending";

  const run = (action: () => Promise<CaseDetailDto>) =>
    runBusy(async () => {
      try {
        setOne(await action());
      } catch (failure) {
        fail(failure);
      } finally {
        setAsking(null);
      }
    });

  const decide = (decision: "approve" | "reject", note: string) =>
    run(() => decideApproval(one.id, { decision, note, step: one.step }));

  const aside = (
    <>
      <AsideHeading title={one.title}>
        <CaseStateTag state={one.state} stalled={one.stalled} />
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconUsersGroup />} label="Flow">
          {one.flowName}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconUser />} label="Asked by">
          {one.requestedBy.name}
        </PropertyList.Property>
        {one.amount !== null ? (
          <PropertyList.Property icon={<IconBank />} label="Amount">
            {formatMoney(one.amount, currency)}
          </PropertyList.Property>
        ) : null}
        <PropertyList.Property icon={<IconCalendar />} label="Asked">
          {formatDate(one.startedAt.slice(0, 10))}
        </PropertyList.Property>
        {pending ? (
          <>
            <PropertyList.Property icon={<IconCheck />} label="At">
              {stepLine(one)}
            </PropertyList.Property>
            <PropertyList.Property icon={<IconClock />} label="Waiting">
              {relativeTime(one.stepStartedAt)}
            </PropertyList.Property>
            <PropertyList.Property icon={<IconUser />} label="Waiting on">
              {one.approvers.length === 0
                ? "Nobody can decide it now"
                : one.approvers.map((who) => who.name).join(", ")}
            </PropertyList.Property>
            {one.escalations > 0 ? (
              <PropertyList.Property icon={<IconClock />} label="Escalated">
                {`${one.escalations} of ${WORKFLOW_LIMITS.escalations}`}
              </PropertyList.Property>
            ) : null}
          </>
        ) : one.decidedAt ? (
          <PropertyList.Property icon={<IconCalendar />} label="Decided">
            {formatDate(one.decidedAt.slice(0, 10))}
          </PropertyList.Property>
        ) : null}
      </PropertyList.Root>
      {one.stalled && pending ? (
        <div className={"slatepencil-px_3 slatepencil-pt_2"}>
          <Text color="danger">
            It was escalated as far as it goes and nobody acted. An administrator has to step in.
          </Text>
        </div>
      ) : null}
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-p_3"
        }
      >
        {one.can.decide ? (
          <>
            <Button
              variant="solid"
              color="accent"
              disabled={busy}
              startIcon={<IconCheck size="var(--t-icon-size-md)" />}
              onClick={() => setAsking("approve")}
            >
              Approve
            </Button>
            <Button variant="outline" disabled={busy} onClick={() => setAsking("reject")}>
              Reject
            </Button>
          </>
        ) : null}
        {one.can.reassign ? (
          <Button variant="outline" disabled={busy} onClick={() => setAsking("handover")}>
            Hand this step to someone
          </Button>
        ) : null}
        {one.can.retry ? (
          <Button variant="outline" disabled={busy} onClick={() => setAsking("retry")}>
            Start this step over
          </Button>
        ) : null}
        {one.can.cancel ? (
          <Button
            variant="ghost"
            color="danger"
            disabled={busy}
            onClick={() => setAsking("cancel")}
          >
            Withdraw request
          </Button>
        ) : null}
      </div>
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Request"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          {
            id: "request",
            label: "Request",
            icon: IconFile,
            content: (
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
                }
              >
                <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
                  <Text weight="medium">What is asked</Text>
                  <Text className={"slatepencil-white-space_pre-wrap"} color="secondary">
                    {one.details === "" ? "No further details." : one.details}
                  </Text>
                </div>
                <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
                  <Text weight="medium">The route it takes</Text>
                  <ol
                    className={
                      "slatepencil-m_0 slatepencil-ps_5 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
                    }
                  >
                    {one.route.steps.map((step, index) => (
                      <li key={step.name + index}>
                        <Text render={<span />}>{step.name}</Text>{" "}
                        {pending && index + 1 === one.step ? (
                          <Tag color="amber" weight="medium">
                            Waiting here
                          </Tag>
                        ) : index + 1 < one.step || one.state === "approved" ? (
                          <Tag color="green" weight="medium">
                            Approved
                          </Tag>
                        ) : null}
                      </li>
                    ))}
                  </ol>
                  <Text color="tertiary">
                    It keeps this route even if the flow is changed after.
                  </Text>
                </div>
              </div>
            ),
          },
          {
            id: "history",
            label: "History",
            icon: IconClock,
            content: <ApprovalHistory events={one.events} />,
          },
        ]}
      />
      <NoteDialog
        open={asking === "approve"}
        busy={busy}
        title="Approve this step?"
        description={`${one.requestedBy.name} is told when the whole request is decided.`}
        label="Note (optional)"
        required={false}
        confirmLabel="Approve"
        maxLength={WORKFLOW_LIMITS.note}
        onSubmit={(note) => void decide("approve", note)}
        onClose={() => setAsking(null)}
      />
      <NoteDialog
        open={asking === "reject"}
        busy={busy}
        title="Reject this request"
        description="It ends here. The person who asked sees why."
        label="Why is it rejected?"
        required
        confirmLabel="Reject"
        tone="danger"
        maxLength={WORKFLOW_LIMITS.note}
        onSubmit={(note) => void decide("reject", note)}
        onClose={() => setAsking(null)}
      />
      <NoteDialog
        open={asking === "retry"}
        busy={busy}
        title="Start this step over?"
        description="Its approvers are told again, and the escalations begin again from the first."
        label="Note (optional)"
        required={false}
        confirmLabel="Start over"
        maxLength={WORKFLOW_LIMITS.note}
        onSubmit={(note) => void run(() => startOver(one.id, note))}
        onClose={() => setAsking(null)}
      />
      <HandoverDialog
        open={asking === "handover"}
        busy={busy}
        members={members}
        onSubmit={(input) => void run(() => handOver(one.id, input))}
        onClose={() => setAsking(null)}
      />
      <ConfirmDialog
        open={asking === "cancel"}
        title="Withdraw this request?"
        body="It stops here and nobody has to decide it. This cannot be undone."
        confirmLabel="Withdraw"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void run(() => cancelApproval(one.id, ""))}
      />
    </>
  );
}
