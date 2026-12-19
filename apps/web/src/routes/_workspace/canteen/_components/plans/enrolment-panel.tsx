import { useState } from "react";

import {
  Button,
  Chip,
  Heading,
  IconCalendar,
  IconCash,
  IconTag,
  IconTicket,
  IconUser,
  PropertyList,
  SidePanel,
  Text,
  DetailSection,
} from "@repo/ui";

import { SLOT_LABELS, type EnrolmentDto } from "@/lib/domain/canteen";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useMoney } from "@/lib/format/currency-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { cancelPlan } from "../../_lib/canteen-api";
import { daysSentence } from "../../_lib/words";
import { EnrolmentStateTag } from "./enrolments-table";

/**
 * One meal plan beside the list. Cancelling is for people trusted with money, and says what will
 * happen first: a plan that has not started is given back in full, one that has started stops
 * today and is not refunded.
 */
export function EnrolmentPanel({
  enrolment,
  canCancel,
  onChanged,
  onClose,
}: {
  enrolment: EnrolmentDto;
  canCancel: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const money = useMoney();
  const formatDate = useFormatDate();
  const fail = useFailureToast();
  const [asking, setAsking] = useState(false);
  const [busy, runBusy] = useBusy();
  const live = enrolment.state === "upcoming" || enrolment.state === "running";
  const refunded = enrolment.state === "upcoming";

  async function cancel() {
    await runBusy(async () => {
      try {
        await cancelPlan(enrolment.id);
        setAsking(false);
        onChanged();
      } catch (failure) {
        setAsking(false);
        fail(failure);
      }
    });
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconTicket size="var(--t-icon-size-md)" />}>
            {enrolment.planName}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {enrolment.studentName}
          </Heading>
          <Text color="tertiary">{enrolment.admissionNumber}</Text>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconTicket />} label="Plan">
            {enrolment.planName}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Pays for">
            {`${SLOT_LABELS[enrolment.slot]}, ${daysSentence(enrolment.weekdays)}`}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="From">
            {formatDate(enrolment.fromDay)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="To">
            {formatDate(enrolment.toDay)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCash />} label="Paid">
            {money(enrolment.price)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUser />} label="Now">
            <EnrolmentStateTag state={enrolment.state} />
          </PropertyList.Property>
        </PropertyList.Root>

        {canCancel && live ? (
          <DetailSection title="Cancel">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <div>
                <Button size="sm" color="danger" variant="outline" onClick={() => setAsking(true)}>
                  Cancel this plan
                </Button>
              </div>
              <Text color="tertiary">
                {refunded
                  ? `It has not started, so ${money(enrolment.price)} goes back into the wallet.`
                  : "It has started, so it stops today and nothing is refunded. A correction to the wallet can give part of it back."}
              </Text>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>
      <ConfirmDialog
        open={asking}
        title="Cancel this meal plan?"
        body={
          refunded
            ? `${money(enrolment.price)} goes back into the wallet.`
            : "It stops today. Nothing is refunded."
        }
        confirmLabel="Cancel the plan"
        tone="danger"
        busy={busy}
        onConfirm={() => void cancel()}
        onCancel={() => setAsking(false)}
      />
    </>
  );
}
