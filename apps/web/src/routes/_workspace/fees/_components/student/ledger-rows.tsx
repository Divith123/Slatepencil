import { cx } from "@repo/ui/class-names";
import { Link } from "@/lib/nav";

import { IconEdit, IconTrash, OverflowingTextWithTooltip, Tag, Text } from "@repo/ui";

import { RowActionsMenu } from "@/routes/_components/lists/controls/row-actions-menu";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { METHOD_LABELS, type Charge, type PaymentSummary } from "../../_lib/types";
import { ChargeStatusTag } from "../status-tag";
const ROW_TEXT =
  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_0.5";
const ROW_TITLE =
  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_2";
const ROW_AMOUNT = "slatepencil-flex-sh_0 slatepencil-pt_0.5";
const SHRINKABLE = "slatepencil-min-w_0px";

export function ChargeRow({
  charge,
  currency,
  canEdit,
  canDelete,
  onEdit,
  onRemove,
}: {
  charge: Charge;
  currency: string;
  canEdit: boolean;
  canDelete: boolean;
  onEdit: () => void;
  onRemove: () => void;
}) {
  const formatDate = useFormatDate();
  const net = charge.amount - charge.discount;
  const removable = canDelete && charge.paid === 0;
  const detail =
    charge.paid > 0
      ? `Due ${formatDate(charge.dueDate)} · Paid ${formatMoney(charge.paid, currency)}`
      : `Due ${formatDate(charge.dueDate)}`;

  return (
    <div
      className={cx(
        "group",
        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter focusWithin:slatepencil-bg-c_background.transparent.lighter",
      )}
    >
      <div className={ROW_TEXT}>
        <div className={ROW_TITLE}>
          <Text render={<span className={SHRINKABLE} />} weight="medium">
            <OverflowingTextWithTooltip text={charge.name} />
          </Text>
          <ChargeStatusTag status={charge.status} />
        </div>
        <Text color="tertiary">{detail}</Text>
        {charge.discount > 0 ? (
          <Text color="tertiary" render={<div className={SHRINKABLE} />}>
            <OverflowingTextWithTooltip
              text={`Discount ${formatMoney(charge.discount, currency)}${charge.discountNote ? ` · ${charge.discountNote}` : ""}`}
            />
          </Text>
        ) : null}
      </div>
      <Text weight="medium" className={ROW_AMOUNT}>
        {formatMoney(net, currency)}
      </Text>
      {canEdit ? (
        <RowActionsMenu
          label={`Options for ${charge.name}`}
          actions={[
            {
              id: "edit",
              label: "Edit",
              icon: <IconEdit size="var(--t-icon-size-md)" />,
              onSelect: onEdit,
            },
            ...(removable
              ? [
                  {
                    id: "remove",
                    label: "Remove",
                    danger: true,
                    icon: <IconTrash size="var(--t-icon-size-md)" />,
                    onSelect: onRemove,
                  },
                ]
              : []),
          ]}
        />
      ) : null}
    </div>
  );
}

export function PaymentRow({ payment, currency }: { payment: PaymentSummary; currency: string }) {
  const formatDate = useFormatDate();
  const detail = [formatDate(payment.paidOn), METHOD_LABELS[payment.method], payment.reference]
    .filter(Boolean)
    .join(" · ");
  return (
    <Link
      href={`/receipts/${payment.id}`}
      target="_blank"
      className={
        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter [&:focus-visible]:slatepencil-bg-c_background.transparent.lighter"
      }
    >
      <div className={ROW_TEXT}>
        <div className={ROW_TITLE}>
          <Text render={<span />} weight="medium">
            {receiptLabel(payment.receiptNumber)}
          </Text>
          {payment.voidedAt ? (
            <Tag color="gray" weight="medium" overflow="keep">
              Voided
            </Tag>
          ) : null}
        </div>
        <Text color="tertiary" render={<div className={SHRINKABLE} />}>
          <OverflowingTextWithTooltip text={detail} />
        </Text>
      </div>
      <Text
        weight="medium"
        color={payment.voidedAt ? "tertiary" : "primary"}
        className={ROW_AMOUNT}
      >
        {formatMoney(payment.amount, currency)}
      </Text>
    </Link>
  );
}
