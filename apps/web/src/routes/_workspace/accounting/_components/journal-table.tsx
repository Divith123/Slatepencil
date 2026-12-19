import { useMemo } from "react";

import {
  IconAlignLeft,
  IconArrowDown,
  IconArrowUp,
  IconCalendar,
  IconTag,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney } from "@/lib/domain/money";
import { ACCOUNT_LABELS, KIND_LABELS, type JournalEntry, type JournalRow } from "../_lib/types";

const KIND_COLORS = {
  charge: "sky",
  payment: "green",
  refund: "orange",
  payroll: "violet",
} as const;

/** The journal's lines as table rows: one row per debit or credit, its entry named beside it. */
export function toJournalRows(entries: readonly JournalEntry[]): JournalRow[] {
  return entries.flatMap((entry) =>
    entry.lines.map((line, at) => ({
      id: `${entry.sourceId}-${at}`,
      date: entry.date,
      kind: entry.kind,
      label: entry.label,
      account: line.account,
      side: line.side,
      amount: line.amount,
      memo: line.memo,
    })),
  );
}

export function JournalTable({
  rows,
  total,
  currency,
  hasMore,
  pending,
  onEndReached,
}: {
  rows: readonly JournalRow[];
  total: number;
  currency: string;
  hasMore: boolean;
  /** The rows are being replaced by a new period. */
  pending?: boolean;
  onEndReached: () => void;
}) {
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<JournalRow>[]>(
    () => [
      {
        id: "entry",
        label: "Entry",
        icon: <IconTag />,
        width: 220,
        primary: true,
        render: (row) => (
          <>
            {row.label}
            <Tag color={KIND_COLORS[row.kind]} weight="medium" overflow="keep">
              {KIND_LABELS[row.kind]}
            </Tag>
          </>
        ),
      },
      {
        id: "date",
        label: "Date",
        icon: <IconCalendar />,
        width: 110,
        tone: "secondary",
        render: (row) => formatDate(row.date),
      },
      {
        id: "account",
        label: "Account",
        icon: <IconAlignLeft />,
        width: 190,
        tone: "secondary",
        render: (row) => ACCOUNT_LABELS[row.account],
      },
      {
        id: "debit",
        label: "Debit",
        icon: <IconArrowUp />,
        width: 130,
        tone: "secondary",
        render: (row) => (row.side === "debit" ? formatMoney(row.amount, currency) : ""),
      },
      {
        id: "credit",
        label: "Credit",
        icon: <IconArrowDown />,
        width: 130,
        tone: "secondary",
        render: (row) => (row.side === "credit" ? formatMoney(row.amount, currency) : ""),
      },
      {
        id: "memo",
        label: "Memo",
        icon: <IconAlignLeft />,
        width: 220,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.memo} />,
      },
    ],
    [currency, formatDate],
  );

  return (
    <DataGrid
      label="Journal"
      storageKey="accounting-journal"
      columns={columns}
      rows={rows}
      rowName={(row) => row.label}
      total={total}
      noun="entries"
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
