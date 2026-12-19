import { useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconCash,
  IconClock,
  IconReceipt,
  IconUser,
  PropertyList,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { SLOT_LABELS, type OrderDto } from "@/lib/domain/canteen";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useMoney } from "@/lib/format/currency-context";
import { stampOf } from "@/lib/time/stamps";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { refundOrder } from "../../_lib/canteen-api";
import { RefundDialog } from "./refund-dialog";

/**
 * One order beside the list: what was sold and at what price, who took it, and, for someone who
 * may, giving it back. A refunded order stays on the list with who gave it back and why.
 */
export function OrderPanel({
  order,
  canRefund,
  onChanged,
  onClose,
}: {
  order: OrderDto;
  canRefund: boolean;
  onChanged: (next: OrderDto) => void;
  onClose: () => void;
}) {
  const money = useMoney();
  const fail = useFailureToast();
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  async function refund(reason: string, restock: boolean) {
    await runBusy(async () => {
      setError(null);
      try {
        const next = await refundOrder(order.id, { reason, restock });
        setAsking(false);
        onChanged(next);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The order could not be refunded.");
        fail(failure);
      }
    });
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconReceipt size="var(--t-icon-size-md)" />}>
            {`Order ${order.number}`}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {order.studentName}
          </Heading>
          <Text color="tertiary">
            {[order.admissionNumber, order.className].filter(Boolean).join(" · ")}
          </Text>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconClock />} label="Taken">
            {stampOf(order.at)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUser />} label="Taken by">
            {order.actorName || "Not recorded"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCash />} label="Charged">
            {order.total === 0 ? "Nothing: paid by a plan" : money(order.total)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconReceipt />} label="Now">
            {order.status === "refunded" ? (
              <Tag color="amber" weight="medium">
                Refunded
              </Tag>
            ) : (
              <Tag color="green" weight="medium">
                Paid
              </Tag>
            )}
          </PropertyList.Property>
        </PropertyList.Root>

        <DetailSection title="What was sold" count={order.lines.length}>
          {order.lines.map((line) => (
            <div
              key={`${line.itemId}-${line.name}`}
              className={
                "slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
              }
            >
              <div>
                <Text>{`${line.qty} × ${line.name}`}</Text>
                <Text color="tertiary">
                  {`${SLOT_LABELS[line.slot]}, ${money(line.unitPrice)} each${line.coveredQty > 0 ? ", one paid by a plan" : ""}`}
                </Text>
              </div>
              <Text>{line.lineTotal === 0 ? "Free" : money(line.lineTotal)}</Text>
            </div>
          ))}
        </DetailSection>

        {order.status === "refunded" ? (
          <DetailSection title="Refund">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
              }
            >
              <Text>{order.refundReason}</Text>
              <Text color="tertiary">
                {`Given back by ${order.refundedByName || "someone"}${order.refundedAt ? `, ${stampOf(order.refundedAt)}` : ""}.`}
              </Text>
            </div>
          </DetailSection>
        ) : canRefund ? (
          <DetailSection title="Refund">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <div>
                <Button size="sm" color="danger" variant="outline" onClick={() => setAsking(true)}>
                  Refund this order
                </Button>
              </div>
              <Text color="tertiary">
                An order is given back in full, once. The money returns to the wallet.
              </Text>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>

      <RefundDialog
        open={asking}
        busy={busy}
        error={error}
        orderLabel={`order ${order.number}`}
        amountLabel={order.total === 0 ? "" : money(order.total)}
        onSubmit={(reason, restock) => void refund(reason, restock)}
        onClose={() => {
          setAsking(false);
          setError(null);
        }}
      />
    </>
  );
}
