import { useState } from "react";

import {
  Button,
  DetailSection,
  Dialog,
  IconCheck,
  IconWallet,
  IconX,
  Input,
  LightButton,
  LightIconButton,
  Tag,
  Text,
  useToast,
} from "@repo/ui";

import { useBusy } from "@/lib/ui/busy";
import { formatMoney, parseMoney, receiptLabel, toInputValue } from "@/lib/domain/money";
import { useFormatDate } from "@/lib/time/date-format-context";
import { requestRefund } from "../../_lib/fees-api";
import { REFUND_STATUS_LABELS, type Receipt, type Refund } from "../../_lib/types";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

const REFUND_TONE: Record<Refund["status"], "green" | "amber" | "gray"> = {
  approved: "green",
  pending: "amber",
  rejected: "gray",
};

/**
 * What has been asked back on a receipt, with the approve and decline buttons for whoever is
 * allowed to answer someone else's request, and the form to ask for money back.
 */
export function RefundSection({
  receipt,
  canEdit,
  canDelete,
  memberId,
  onDecide,
  onChanged,
}: {
  receipt: Receipt;
  /** Holds `fees.edit`: recording the request. */
  canEdit: boolean;
  /** Holds `fees.delete`: answering a request. */
  canDelete: boolean;
  /** Who is reading, so their own request is not offered to them for approval. */
  memberId: string;
  onDecide: (refund: Refund, decision: "approve" | "reject") => void;
  onChanged: (receipt: Receipt) => void;
}) {
  const formatDate = useFormatDate();
  const { enqueueToast } = useToast();
  const [asking, setAsking] = useState(false);
  const [amount, setAmount] = useState("");
  const [reason, setReason] = useState("");
  const [askError, setAskError] = useState<string | null>(null);
  const [askBusy, runAsk] = useBusy();

  function openRefund() {
    setAmount(toInputValue(receipt.refundable, receipt.currency));
    setReason("");
    setAskError(null);
    setAsking(true);
  }

  async function submitRefund() {
    const minor = parseMoney(amount, receipt.currency);
    if (minor === null || minor <= 0) return setAskError("Enter the amount to send back.");
    if (minor > receipt.refundable) {
      return setAskError(
        `That is more than the ${formatMoney(receipt.refundable, receipt.currency)} this receipt can still give back.`,
      );
    }
    if (reason.trim().length < 3) return setAskError("Say why the money is going back.");

    await runAsk(async () => {
      setAskError(null);
      try {
        const next = await requestRefund(receipt.id, minor, reason.trim());
        setAsking(false);
        onChanged(next);
        enqueueToast({
          variant: "success",
          children: `Refund asked for on ${receiptLabel(next.receiptNumber)}`,
          duration: 2500,
        });
      } catch (failure) {
        setAskError(
          failure instanceof Error ? failure.message : "The refund could not be asked for.",
        );
      }
    });
  }

  return (
    <>
      <DetailSection
        title="Refunds"
        count={receipt.refunds.length}
        action={
          canEdit && receipt.refundable > 0 ? (
            <LightIconButton
              size="sm"
              emphasis="subtle"
              aria-label="Ask for money back"
              tooltip="Ask for money back"
              onClick={openRefund}
            >
              <IconWallet />
            </LightIconButton>
          ) : undefined
        }
      >
        {receipt.refunds.length === 0 ? (
          <div className={"slatepencil-px_3 slatepencil-py_1"}>
            <Text color="tertiary">Nothing has been asked back on this receipt.</Text>
          </div>
        ) : (
          <>
            {receipt.refundable < receipt.amount ? (
              <div className={"slatepencil-px_3 slatepencil-py_1"}>
                <Text color="tertiary">
                  {`${formatMoney(receipt.refundable, receipt.currency)} of this receipt can still be sent back.`}
                </Text>
              </div>
            ) : null}
            {receipt.refunds.map((refund) => (
              <div
                key={refund.id}
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3 slatepencil-py_2"
                }
              >
                <div
                  className={
                    "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
                  }
                >
                  <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
                    <Tag color={REFUND_TONE[refund.status]} weight="medium" overflow="keep">
                      {REFUND_STATUS_LABELS[refund.status]}
                    </Tag>
                    <Text weight="medium">{formatMoney(refund.amount, receipt.currency)}</Text>
                  </div>
                  {canDelete && refund.status === "pending" && refund.raisedById !== memberId ? (
                    <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
                      <LightButton
                        startIcon={<IconCheck size="var(--t-icon-size-md)" />}
                        onClick={() => onDecide(refund, "approve")}
                      >
                        Approve
                      </LightButton>
                      <LightButton
                        startIcon={<IconX size="var(--t-icon-size-md)" />}
                        onClick={() => onDecide(refund, "reject")}
                      >
                        Decline
                      </LightButton>
                    </div>
                  ) : null}
                </div>
                <Text color="secondary">{refund.reason}</Text>
                <Text color="tertiary">
                  {refund.status === "pending"
                    ? `Asked by ${refund.raisedByName} on ${formatDate(refund.raisedOn)}`
                    : `${REFUND_STATUS_LABELS[refund.status]} by ${refund.decidedByName} on ${formatDate(refund.decidedOn)}`}
                </Text>
                {refund.status === "pending" && refund.raisedById === memberId ? (
                  <Text color="tertiary">You asked for this. Someone else approves it.</Text>
                ) : null}
                {refund.decisionNote ? <Text color="tertiary">{refund.decisionNote}</Text> : null}
              </div>
            ))}
          </>
        )}
      </DetailSection>

      <Dialog.Root
        open={asking}
        onOpenChange={(next) => !next && setAsking(false)}
        disablePointerDismissal
      >
        <Dialog.Popup size="md">
          <Dialog.Header>
            <Dialog.Title>Ask for money back</Dialog.Title>
          </Dialog.Header>
          <Dialog.Body>
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
              <Text color="secondary">
                {`Up to the ${formatMoney(receipt.refundable, receipt.currency)} of ${receiptLabel(receipt.receiptNumber)} that can still be sent back. Someone else approves it.`}
              </Text>
              <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
                <Text size="sm" weight="medium">
                  Amount
                </Text>
                <MoneyInput
                  label="Amount to send back"
                  currency={receipt.currency}
                  invalid={askError !== null}
                  focusOnMount
                  value={amount}
                  onValueChange={(next) => {
                    setAmount(next);
                    setAskError(null);
                  }}
                />
                <Input
                  autoComplete="off"
                  aria-label="Why the money is going back"
                  placeholder="Why is the money going back?"
                  value={reason}
                  onValueChange={(next) => {
                    setReason(next);
                    setAskError(null);
                  }}
                />
                {askError ? (
                  <Text color="danger" role="alert">
                    {askError}
                  </Text>
                ) : null}
              </div>
            </div>
          </Dialog.Body>
          <Dialog.Footer>
            <Button disabled={askBusy} onClick={() => setAsking(false)} type="button">
              Cancel
            </Button>
            <Button
              loading={askBusy}
              onClick={() => void submitRefund()}
              type="button"
              variant="solid"
              color="accent"
            >
              Ask for it back
            </Button>
          </Dialog.Footer>
        </Dialog.Popup>
      </Dialog.Root>
    </>
  );
}
