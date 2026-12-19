import { useEffect, useState } from "react";

import {
  RECEIPT_LABEL,
  reachedShare,
  type NoticeReachDto,
  type ReachTally,
  type ReceiptState,
} from "@/lib/domain/notices";
import { Button, DetailSection, IconSend, ProgressBar, Tag, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { plural } from "@/lib/format/plural";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchReach, remindAbout } from "../_lib/notices-api";
import type { Notice } from "../_lib/types";

const COLOR: Record<ReceiptState, "gray" | "sky" | "green" | "amber"> = {
  waiting: "gray",
  read: "sky",
  acknowledged: "green",
  earlier: "amber",
};

function Group({ label, tally, asks }: { label: string; tally: ReachTally; asks: boolean }) {
  if (tally.target === 0) return null;
  const share = reachedShare(tally, asks) ?? 0;
  const done = asks ? tally.acknowledged : tally.read;
  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
      <Text weight="medium">{`${label}: ${done} of ${tally.target} ${asks ? "confirmed" : "opened it"}`}</Text>
      <ProgressBar
        value={share}
        minimumFill="none"
        shape="rounded"
        size="sm"
        ariaLabel={`${label}: ${share}%`}
      />
      {asks ? <Text color="tertiary">{`${tally.read} of ${tally.target} opened it.`}</Text> : null}
    </div>
  );
}

/**
 * Who a notice was addressed to and where each of them stands: how many opened it, how many
 * confirmed it, and the names of those who have not. Shown only to whoever may see it.
 */
export function NoticeReach({ notice }: { notice: Notice }) {
  const terms = useTerms();
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [reach, setReach] = useState<NoticeReachDto | null>(null);
  const [state, setState] = useState("");
  const [note, setNote] = useState<string | null>(null);
  const published = notice.status !== "draft";

  useEffect(() => {
    if (!published) return;
    const controller = new AbortController();
    fetchReach(notice.id, { state, q: "" }, controller.signal)
      .then(setReach)
      .catch((failure) => !controller.signal.aborted && fail(failure));
    return () => controller.abort();
  }, [
    notice.id,
    notice.revision,
    notice.requireAcknowledgement,
    notice.acknowledgedAt,
    published,
    state,
    fail,
  ]);

  if (!published) {
    return (
      <DetailSection title="Who has read it">
        <div className={"slatepencil-px_3 slatepencil-pb_3"}>
          <Text color="tertiary">Nobody can read it until it is published.</Text>
        </div>
      </DetailSection>
    );
  }
  if (reach === null) return null;

  const asks = reach.requireAcknowledgement;
  const waiting =
    reach.staff.target +
    reach.families.target -
    reach.staff.acknowledged -
    reach.families.acknowledged;

  const remind = () =>
    runBusy(async () => {
      try {
        const result = await remindAbout(notice.id);
        setNote(
          result.failed === 0
            ? `Reminded ${plural(result.sent, "person", "people")}.`
            : `Reminded ${result.sent}. ${result.failed} could not be emailed.`,
        );
        setReach(await fetchReach(notice.id, { state, q: "" }));
      } catch (failure) {
        fail(failure);
      }
    });

  return (
    <DetailSection title="Who has read it" count={reach.total}>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-px_3 slatepencil-pb_3"
        }
      >
        <Group label="The team" tally={reach.staff} asks={asks} />
        <Group label={terms.guardian.many} tally={reach.families} asks={asks} />
        {reach.withoutAccount > 0 ? (
          <Text color="secondary">
            {say(
              `${plural(reach.withoutAccount, "{guardian} has", "{guardian.many} have")} no account in the portal, so cannot read it.`,
            )}
          </Text>
        ) : null}
        {asks ? (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-ai_flex-start"
            }
          >
            {waiting === 0 ? (
              <Text color="secondary">Everyone has confirmed it.</Text>
            ) : (
              <Button
                variant="outline"
                loading={busy}
                startIcon={<IconSend size="var(--t-icon-size-md)" />}
                onClick={() => void remind()}
              >
                {`Remind ${plural(waiting, "person who has not confirmed", "people who have not confirmed")}`}
              </Button>
            )}
            {reach.remindedAt ? (
              <Text color="tertiary">{`Last reminded ${relativeTime(reach.remindedAt)}.`}</Text>
            ) : null}
            {note ? (
              <Text color="secondary" render={<output />}>
                {note}
              </Text>
            ) : null}
          </div>
        ) : null}
        <OptionSelect
          label="Show"
          value={state}
          options={[
            { value: "", label: "Everyone" },
            ...(
              ["waiting", "read", ...(asks ? ["acknowledged", "earlier"] : [])] as ReceiptState[]
            ).map((one) => ({ value: one, label: RECEIPT_LABEL[one] })),
          ]}
          onChange={(next) => setState(next ?? "")}
        />
        <ul
          aria-label="People addressed"
          className={
            "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1.5"
          }
        >
          {reach.people.map((one) => (
            <li
              key={one.userId}
              className={
                "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
              }
            >
              <Text render={<span />}>{one.name}</Text>
              <Tag color={COLOR[one.state]} weight="medium" overflow="keep">
                {RECEIPT_LABEL[one.state]}
              </Tag>
            </li>
          ))}
        </ul>
        {reach.people.length < reach.total ? (
          <Text color="tertiary">{`Showing ${reach.people.length} of ${reach.total}.`}</Text>
        ) : null}
      </div>
    </DetailSection>
  );
}
