import { useMemo, useState } from "react";

import {
  IconAlignLeft,
  IconCalendar,
  IconCash,
  IconRefresh,
  IconTag,
  IconUser,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { FilterChip, PeriodButton } from "@/routes/_components/lists/controls/view-filters";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { formatMoney } from "@/lib/domain/money";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import { PERIOD_LABELS, periodRange, type PeriodId } from "@/lib/time/periods";
import { fetchAdjustments } from "../_lib/accounting-api";
import { ADJUSTMENT_LABELS, type Adjustment } from "../_lib/types";

const KIND_COLORS = { refund: "orange", void: "gray", discount: "amber" } as const;

const STATUS_LABELS: Record<NonNullable<Adjustment["status"]>, string> = {
  pending: "Waiting",
  approved: "Approved",
  rejected: "Declined",
};

const STATUS_COLORS: Record<NonNullable<Adjustment["status"]>, "orange" | "green" | "red"> = {
  pending: "orange",
  approved: "green",
  rejected: "red",
};

/** The question the view holds: which period the log is open on. */
type Filters = {
  /** Which period picker entry is on; the dates below follow from it. */
  period: PeriodId;
  from: string;
  to: string;
};

/** The log opens on the month it sits in; the picker narrows or widens it. */
const DEFAULT_PERIOD: PeriodId = "month";

export function AdjustmentsView({
  initial,
}: {
  initial: { adjustments: Adjustment[]; currency: string; today: string };
}) {
  const fail = useFailureToast();
  const { currency, today } = initial;
  const defaultFilters = useMemo<Filters>(
    () => ({ period: DEFAULT_PERIOD, from: `${today.slice(0, 7)}-01`, to: today }),
    [today],
  );
  const [filters, setFilters] = useState(defaultFilters);
  const [rows, setRows] = useState(initial.adjustments);
  const [loading, setLoading] = useState(false);

  async function changeFilters(next: Filters) {
    setFilters(next);
    setLoading(true);
    try {
      const page = await fetchAdjustments(next);
      setRows(page.adjustments);
    } catch (failure) {
      fail(failure);
    } finally {
      setLoading(false);
    }
  }

  function setPeriod(period: PeriodId) {
    void changeFilters({ period, ...periodRange(period, today) });
  }

  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<Adjustment>[]>(
    () => [
      {
        id: "what",
        label: "What",
        icon: <IconTag />,
        width: 260,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.label} />,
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
        id: "kind",
        label: "Kind",
        icon: <IconRefresh />,
        width: 150,
        tone: "secondary",
        render: (row) => (
          <Tag color={KIND_COLORS[row.kind]} weight="medium" overflow="keep">
            {ADJUSTMENT_LABELS[row.kind]}
          </Tag>
        ),
      },
      {
        id: "amount",
        label: "Amount",
        icon: <IconCash />,
        width: 130,
        tone: "secondary",
        render: (row) => formatMoney(row.amount, currency),
      },
      {
        id: "by",
        label: "By",
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (row) => (row.by === "" ? "—" : <OverflowingTextWithTooltip text={row.by} />),
      },
      {
        id: "note",
        label: "Note",
        icon: <IconAlignLeft />,
        width: 240,
        tone: "secondary",
        render: (row) => (row.note === "" ? "—" : <OverflowingTextWithTooltip text={row.note} />),
      },
      {
        id: "state",
        label: "State",
        icon: <IconRefresh />,
        width: 120,
        tone: "secondary",
        render: (row) =>
          row.status === undefined ? (
            ""
          ) : (
            <Tag color={STATUS_COLORS[row.status]} weight="medium" overflow="keep">
              {STATUS_LABELS[row.status]}
            </Tag>
          ),
      },
    ],
    [currency, formatDate],
  );

  return (
    <RecordListLayout
      empty={
        rows.length === 0 && !loading && filters.period === DEFAULT_PERIOD ? (
          <EmptyList
            mascot="hamster"
            title="No adjustments this month"
            description="Refunds, voided receipts and concessions are logged here as they happen."
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Adjustments view",
        start: (
          <ViewName
            name="Adjustments"
            count={`${rows.length.toLocaleString("en-US")} in the period`}
          />
        ),
        end: <PeriodButton value={filters.period} onChange={setPeriod} />,
        details:
          filters.period !== DEFAULT_PERIOD ? (
            <FilterChip
              name="Period"
              label={PERIOD_LABELS[filters.period]}
              onClear={() => setPeriod(DEFAULT_PERIOD)}
            />
          ) : undefined,
      }}
      panel={{ open: false, label: "Adjustment", content: null }}
    >
      {rows.length === 0 && !loading ? (
        <ListFallback error={null} noMatch="No adjustments in this period." />
      ) : (
        <DataGrid
          label="Adjustments"
          storageKey="accounting-adjustments"
          columns={columns}
          rows={rows}
          rowName={(row) => row.label}
          total={rows.length}
          noun="adjustments"
          pending={loading}
        />
      )}
    </RecordListLayout>
  );
}
