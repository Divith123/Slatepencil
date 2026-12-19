import { useEffect, useState } from "react";

import {
  Button,
  Chip,
  Heading,
  Icon123,
  IconAlignLeft,
  IconCalendar,
  IconCash,
  IconLink,
  IconPrinter,
  IconReceipt,
  IconSchool,
  IconTag,
  IconUser,
  InlineBanner,
  Link,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useFormatDate } from "@/lib/time/date-format-context";
import { fetchReceipt } from "../../_lib/fees-api";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { METHOD_LABELS, type Receipt, type Refund } from "../../_lib/types";
import { RefundSection } from "./refund-section";

/**
 * One receipt: what it took, what it settled, who matched it to the bank and what has been asked
 * back on it. The panel offers the actions the viewer's permissions allow.
 */
export function ReceiptPanel({
  paymentId,
  receipt: updated,
  canEdit,
  canDelete,
  memberId,
  onVoid,
  onReconcile,
  onUnreconcile,
  onDecide,
  onChanged,
  onClose,
}: {
  paymentId: string;
  /** The receipt as it stands after a change made from outside, such as a void. */
  receipt: Receipt | null;
  /** Holds `fees.edit`: matching receipts to the bank. */
  canEdit: boolean;
  /** Holds `fees.delete`: voiding a receipt and answering someone else's refund. */
  canDelete: boolean;
  /** Who is reading, so their own refund is not offered to them for approval. */
  memberId: string;
  onVoid: (receipt: Receipt) => void;
  onReconcile: (receipt: Receipt) => void;
  onUnreconcile: (receipt: Receipt) => void;
  onDecide: (receipt: Receipt, refund: Refund, decision: "approve" | "reject") => void;
  /** Called after a change this panel made itself, so the list and figures follow. */
  onChanged: (receipt: Receipt) => void;
  onClose: () => void;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const [loaded, setLoaded] = useState<Receipt | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const receipt = updated?.id === paymentId ? updated : loaded;

  useEffect(() => {
    let current = true;
    setLoaded(null);
    setFailed(null);
    fetchReceipt(paymentId)
      .then((result) => {
        if (current) setLoaded(result);
      })
      .catch((failure: unknown) => {
        if (current) {
          setFailed(
            failure instanceof Error ? failure.message : "The receipt could not be loaded.",
          );
        }
      });
    return () => {
      current = false;
    };
  }, [paymentId]);

  const voided = receipt?.voidedAt != null;
  const reconciled = receipt?.reconciledOn != null;

  return (
    <>
      <RecordPanelTopBar
        chip={
          receipt ? (
            <Chip variant="soft" startElement={<IconReceipt size="var(--t-icon-size-md)" />}>
              {receiptLabel(receipt.receiptNumber)}
            </Chip>
          ) : null
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!receipt ? (
          <PanelPlaceholder error={failed} />
        ) : (
          <>
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-px_3 slatepencil-pt_3"
              }
            >
              <Heading level={2} size="lg">
                {formatMoney(receipt.amount, receipt.currency)}
              </Heading>
              <Text color="tertiary">{`from ${receipt.studentName}`}</Text>
            </div>
            {voided ? (
              <div className={"slatepencil-px_3 slatepencil-pt_3"}>
                <InlineBanner placement="embedded" status="warning">
                  {`Voided on ${formatDate(receipt.voidedOn)} by ${receipt.voidedByName}: ${receipt.voidReason}`}
                </InlineBanner>
              </div>
            ) : null}
            {reconciled ? (
              <div className={"slatepencil-px_3 slatepencil-pt_3"}>
                <InlineBanner placement="embedded" status="info">
                  {`Matched on ${formatDate(receipt.reconciledOn)} by ${receipt.reconciledByName}${receipt.reconcileReference ? ` against ${receipt.reconcileReference}` : " against the bank"}.`}
                </InlineBanner>
              </div>
            ) : null}
            <PropertyList.Root>
              <PropertyList.Property icon={<IconUser />} label={terms.person.one}>
                {receipt.studentId ? (
                  <Link href={`/fees?open=${receipt.studentId}`}>{receipt.studentName}</Link>
                ) : (
                  receipt.studentName
                )}
              </PropertyList.Property>
              <PropertyList.Property
                icon={<IconSchool />}
                label={terms.group.one}
                placeholder={`No ${lower(terms.group.one)}`}
              >
                {receipt.className || null}
              </PropertyList.Property>
              <PropertyList.Property
                icon={<Icon123 />}
                label={terms.idNumber}
                placeholder="Not set"
              >
                {receipt.admissionNumber || null}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconCalendar />} label="Paid on">
                {formatDate(receipt.paidOn)}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconTag />} label="Method">
                {METHOD_LABELS[receipt.method]}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconLink />} label="Reference" placeholder="None">
                {receipt.reference || null}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconUser />} label="Received by" placeholder="Unknown">
                {receipt.receivedByName || null}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconAlignLeft />} label="Note" placeholder="None">
                {receipt.note || null}
              </PropertyList.Property>
            </PropertyList.Root>

            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-py_2"}>
              <div
                className={
                  "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
                }
              >
                <IconCash size="var(--t-icon-size-md)" aria-hidden />
                <Text weight="medium">Paid for</Text>
              </div>
              {receipt.lines.map((line, index) => (
                <div
                  key={index}
                  className={
                    "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
                  }
                >
                  <Text>{line.description}</Text>
                  <Text>{formatMoney(line.amount, receipt.currency)}</Text>
                </div>
              ))}
            </div>

            {!voided ? (
              <RefundSection
                receipt={receipt}
                canEdit={canEdit}
                canDelete={canDelete}
                memberId={memberId}
                onDecide={(refund, decision) => onDecide(receipt, refund, decision)}
                onChanged={onChanged}
              />
            ) : null}
          </>
        )}
      </SidePanel.Body>
      {receipt ? (
        <SidePanel.Footer>
          {canEdit && !voided && !reconciled ? (
            <Button onClick={() => onReconcile(receipt)}>Reconcile</Button>
          ) : null}
          {canEdit && reconciled ? (
            <Button onClick={() => onUnreconcile(receipt)}>Undo match</Button>
          ) : null}
          {canDelete && !voided ? (
            <Button color="danger" onClick={() => onVoid(receipt)}>
              Void payment
            </Button>
          ) : null}
          <Button
            href={`/receipts/${receipt.id}?print=1`}
            target="_blank"
            variant="solid"
            color="accent"
            startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
          >
            Print receipt
          </Button>
        </SidePanel.Footer>
      ) : null}
    </>
  );
}
