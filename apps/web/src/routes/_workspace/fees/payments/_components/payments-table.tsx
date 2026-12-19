import { useMemo } from "react";

import {
  Icon123,
  IconAlignLeft,
  IconCalendar,
  IconCash,
  IconReceipt,
  IconSchool,
  IconTag,
  IconUser,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { METHOD_LABELS, type PaymentSummary } from "../../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";

/** A voided receipt stays in the list, greyed, so the record of what happened is whole. */
const toneOf = (payment: PaymentSummary) => (payment.voidedAt !== null ? "tertiary" : "primary");

export function PaymentsTable({
  payments,
  total,
  currency,
  openId,
  hasMore,
  onOpen,
  onEndReached,
  pending,
}: {
  payments: PaymentSummary[];
  total: number;
  currency: string;
  openId: string | null;
  hasMore: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
  /** The rows are being replaced by a search or filter. */
  pending?: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const columns = useMemo<GridColumn<PaymentSummary>[]>(
    () => [
      {
        id: "receipt",
        label: "Receipt",
        icon: <IconReceipt />,
        width: 170,
        primary: true,
        tone: toneOf,
        render: (payment) => (
          <>
            {receiptLabel(payment.receiptNumber)}
            {payment.voidedAt !== null ? (
              <Tag color="gray" weight="medium" overflow="keep">
                Voided
              </Tag>
            ) : null}
          </>
        ),
      },
      {
        id: "date",
        label: "Date",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        render: (payment) => formatDate(payment.paidOn),
      },
      {
        id: "student",
        label: terms.person.one,
        icon: <IconAlignLeft />,
        width: 200,
        tone: toneOf,
        render: (payment) => <OverflowingTextWithTooltip text={payment.studentName} />,
      },
      {
        id: "class",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 100,
        tone: "secondary",
        render: (payment) => payment.className,
      },
      {
        id: "method",
        label: "Method",
        icon: <IconTag />,
        width: 130,
        tone: "secondary",
        render: (payment) => METHOD_LABELS[payment.method],
      },
      {
        id: "amount",
        label: "Amount",
        icon: <IconCash />,
        width: 130,
        tone: toneOf,
        render: (payment) => formatMoney(payment.amount, currency),
      },
      {
        id: "reference",
        label: "Reference",
        icon: <Icon123 />,
        width: 140,
        tone: "secondary",
        render: (payment) => <OverflowingTextWithTooltip text={payment.reference} />,
      },
      {
        id: "receivedBy",
        label: "Received by",
        icon: <IconUser />,
        width: 150,
        tone: "secondary",
        render: (payment) => <OverflowingTextWithTooltip text={payment.receivedByName} />,
      },
    ],
    [currency, terms, formatDate],
  );

  return (
    <DataGrid
      label="Payments"
      storageKey="fees-payments"
      columns={columns}
      rows={payments}
      rowName={(payment) => receiptLabel(payment.receiptNumber)}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun="payments"
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
