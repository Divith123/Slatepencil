import { useState } from "react";

import { formatMoney } from "@/lib/domain/money";
import {
  describeValue,
  type AwardDetailDto,
  type AwardOutcomeDto,
} from "@/lib/domain/scholarships";
import {
  Button,
  Callout,
  DetailSection,
  IconBank,
  IconCalendar,
  IconCheck,
  IconClock,
  IconFile,
  IconGift,
  IconMortarboard,
  IconPercent,
  IconRefresh,
  InlineBanner,
  Link,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { plural } from "@/lib/format/plural";
import { useFormatDate } from "@/lib/time/date-format-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useTerms } from "@/lib/institution/terms-context";
import { useCurrency } from "@/lib/format/currency-context";
import { AWARD_STATUS } from "../../_lib/format";
import { decideAward, revokeAward, syncAward } from "../../_lib/scholarships-api";
import { AdjustmentsSheet } from "./adjustments-sheet";
import { AwardHistorySheet } from "./award-history-sheet";
import { NoteDialog } from "@/routes/_components/dialogs/note-dialog";

type Asking = "approve" | "reject" | "revoke" | null;

/**
 * One application: who it is for and where it stands on the left, and on the right the fee lines it
 * took money off and what happened to it. Approving, declining, taking back and applying to new
 * fees are all done here.
 */
export function AwardPage({
  initial,
  initialTab,
  canEdit,
  canDecide,
}: {
  initial: AwardDetailDto;
  initialTab?: string;
  canEdit: boolean;
  canDecide: boolean;
}) {
  const terms = useTerms();
  const currency = useCurrency();
  const formatDate = useFormatDate();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [award, setAward] = useState(initial);
  const [outcome, setOutcome] = useState<AwardOutcomeDto | null>(null);
  const [asking, setAsking] = useState<Asking>(null);
  usePageTitle(`${award.student.name}, ${award.schemeName}`);

  const status = AWARD_STATUS[award.status];

  const run = (action: () => Promise<AwardOutcomeDto>) =>
    runBusy(async () => {
      try {
        const next = await action();
        setAward(next.award);
        setOutcome(next);
      } catch (failure) {
        fail(failure);
      } finally {
        setAsking(null);
      }
    });

  const aside = (
    <>
      <AsideHeading title={award.student.name}>
        <Tag color={status.color} weight="medium">
          {status.label}
        </Tag>
        <Tag color="gray" weight="medium">
          {award.schemeName}
        </Tag>
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconMortarboard />} label={terms.person.one}>
          <Link href={`/students/${award.student.id}`}>
            {[award.student.admissionNumber, award.student.className].filter(Boolean).join(", ") ||
              award.student.name}
          </Link>
        </PropertyList.Property>
        <PropertyList.Property icon={<IconGift />} label="Scholarship">
          <Link href={`/scholarships/schemes/${award.schemeId}`}>{award.schemeName}</Link>
        </PropertyList.Property>
        <PropertyList.Property icon={<IconPercent />} label="Gives">
          {describeValue(award.schemeKind, award.schemeValue, currency)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconBank />} label="Taken off fees">
          {award.awarded > 0 ? formatMoney(award.awarded, currency) : "Nothing"}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label="Applied">
          {formatDate(award.raisedAt.slice(0, 10))}
        </PropertyList.Property>
      </PropertyList.Root>
      <DetailSection title="Why they qualify">
        <div className={"slatepencil-px_3 slatepencil-pb_3"}>
          <Text className={"slatepencil-white-space_pre-wrap"}>{award.statement}</Text>
        </div>
      </DetailSection>

      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"}
      >
        {award.mayDecide ? (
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
            <Button disabled={busy} onClick={() => setAsking("reject")}>
              Decline
            </Button>
          </>
        ) : award.status === "pending" ? (
          <Text color="tertiary">
            {canDecide
              ? "You applied for this, so someone else decides it."
              : "Those who oversee fees decide it."}
          </Text>
        ) : null}
        {award.status === "approved" && canEdit ? (
          <Button
            disabled={busy}
            startIcon={<IconRefresh size="var(--t-icon-size-md)" />}
            onClick={() => void run(() => syncAward(award.id))}
          >
            Apply to fees it missed
          </Button>
        ) : null}
        {award.status === "approved" && canDecide ? (
          <Button
            variant="ghost"
            color="danger"
            disabled={busy}
            onClick={() => setAsking("revoke")}
          >
            Take back
          </Button>
        ) : null}
      </div>
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Application"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          {
            id: "fees",
            label: "Fees",
            icon: IconFile,
            content: (
              <div
                className={
                  "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
                }
              >
                {outcome ? <OutcomeNotice outcome={outcome} /> : null}
                <AdjustmentsSheet adjustments={award.adjustments} status={award.status} />
              </div>
            ),
          },
          {
            id: "history",
            label: "History",
            icon: IconClock,
            content: <AwardHistorySheet award={award} />,
          },
        ]}
      />
      <NoteDialog
        open={asking === "approve"}
        busy={busy}
        title="Approve this application?"
        description={`It takes ${describeValue(award.schemeKind, award.schemeValue, currency)} off ${award.student.name}'s open fees in the days it covers, and off each one raised after.`}
        label="Note (optional)"
        required={false}
        confirmLabel="Approve"
        onSubmit={(note) => void run(() => decideAward(award.id, "approve", note))}
        onClose={() => setAsking(null)}
      />
      <NoteDialog
        open={asking === "reject"}
        busy={busy}
        title="Decline this application"
        description="The person who applied sees why."
        label="Why is it declined?"
        required
        confirmLabel="Decline"
        tone="danger"
        onSubmit={(note) => void run(() => decideAward(award.id, "reject", note))}
        onClose={() => setAsking(null)}
      />
      <NoteDialog
        open={asking === "revoke"}
        busy={busy}
        title="Take this award back"
        description="Every fee it took money off goes back to what it was, and what is owed rises. The history stays."
        label="Why is it taken back?"
        required
        confirmLabel="Take back"
        tone="danger"
        onSubmit={(reason) => void run(() => revokeAward(award.id, reason))}
        onClose={() => setAsking(null)}
      />
    </>
  );
}

/** What the last step did to the fees, and the fees it had to leave alone. */
function OutcomeNotice({ outcome }: { outcome: AwardOutcomeDto }) {
  const currency = useCurrency();
  const formatDate = useFormatDate();
  const done =
    outcome.applied > 0
      ? `Took ${formatMoney(outcome.appliedAmount, currency)} off ${plural(outcome.applied, "fee")}.`
      : outcome.award.status === "revoked"
        ? "Every fee it touched is back as it was."
        : outcome.award.status === "approved"
          ? "No fee needed it this time."
          : null;
  if (done === null && outcome.skipped.length === 0) return null;
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_6 slatepencil-pb_0 mdDown:slatepencil-p_4 mdDown:slatepencil-pb_0"
      }
    >
      {done ? (
        <InlineBanner placement="embedded" status="success">
          {done}
        </InlineBanner>
      ) : null}
      {outcome.skipped.length > 0 ? (
        <Callout
          variant="warning"
          width="full"
          title={`${plural(outcome.skipped.length, "fee")} left alone`}
          description={`${outcome.skipped.length === 1 ? "It carries" : "They carry"} a concession of ${outcome.skipped.length === 1 ? "its" : "their"} own: ${outcome.skipped
            .map(
              (one) =>
                `${one.chargeName}, due ${formatDate(one.chargeDueDate)}, ${formatMoney(one.concession, currency)} off`,
            )
            .join(
              "; ",
            )}. Take that concession off on the fees page and apply the award again, and only one of the two stands.`}
        />
      ) : null}
    </div>
  );
}
