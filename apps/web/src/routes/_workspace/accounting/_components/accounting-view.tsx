import { useMemo, useState } from "react";

import { Button, IconDownload, Link, Text } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { FilterChip, PeriodButton } from "@/routes/_components/lists/controls/view-filters";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { formatMoney } from "@/lib/domain/money";
import { usePagedList } from "@/lib/lists/paged-list";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { PERIOD_LABELS, periodRange, type PeriodId } from "@/lib/time/periods";
import { fetchJournal, fetchSummary } from "../_lib/accounting-api";
import type { AccountingSummary, JournalEntryView } from "../_lib/types";
import { JournalTable, toJournalRows } from "./journal-table";

/** The question the view holds: which period the books are open on. */
type Filters = {
  /** Which period picker entry is on; the dates below follow from it. */
  period: PeriodId;
  from: string;
  to: string;
};

/** The books open on the month they sit in; the picker narrows or widens it. */
const DEFAULT_PERIOD: PeriodId = "month";

export function AccountingView({
  summary: initialSummary,
  initial,
}: {
  summary: AccountingSummary | null;
  initial: { entries: JournalEntryView[]; total: number; currency: string; today: string };
}) {
  const fail = useFailureToast();
  const { currency, today } = initial;
  const defaultFilters = useMemo<Filters>(
    () => ({ period: DEFAULT_PERIOD, from: `${today.slice(0, 7)}-01`, to: today }),
    [today],
  );
  const [summary, setSummary] = useState(initialSummary);
  const list = usePagedList({
    initial: { items: initial.entries, total: initial.total },
    defaultFilters,
    fetchPage: fetchJournal,
    failure: "The journal could not be loaded.",
  });

  const { items, total, query } = list;
  const empty = total === 0 && !list.loading && query.period === DEFAULT_PERIOD;

  async function refreshSummary(period: Filters) {
    try {
      setSummary(await fetchSummary(period));
    } catch (failure) {
      fail(failure);
    }
  }

  function setPeriod(period: PeriodId) {
    const next: Filters = { period, ...periodRange(period, today) };
    list.setFilters(next);
    void refreshSummary(next);
  }

  const receivedTotal = (summary?.received ?? []).reduce((sum, row) => sum + row.amount, 0);
  const receivedCount = (summary?.received ?? []).reduce((sum, row) => sum + row.count, 0);
  const csvQuery = new URLSearchParams();
  if (query.from !== "") csvQuery.set("from", query.from);
  if (query.to !== "") csvQuery.set("to", query.to);
  const csv = csvQuery.size === 0 ? "journal.csv" : `journal.csv?${csvQuery}`;

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            mascot="hamster"
            title="No entries this month"
            description="Bills and receipts appear in the journal as they happen."
          />
        ) : undefined
      }
      lead={
        summary ? (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
            <StatStrip
              stats={[
                {
                  label: "Billed",
                  value: formatMoney(summary.billed, currency),
                  hint:
                    summary.discounted > 0
                      ? `${formatMoney(summary.discounted, currency)} in concessions`
                      : undefined,
                },
                {
                  label: "Received",
                  value: formatMoney(receivedTotal, currency),
                  hint:
                    receivedCount > 0
                      ? `${receivedCount.toLocaleString("en-US")} receipts`
                      : "No receipts yet",
                },
                {
                  label: "Refunded",
                  value: formatMoney(summary.refunded, currency),
                  hint:
                    summary.pendingRefunds.count > 0
                      ? `${summary.pendingRefunds.count.toLocaleString("en-US")} awaiting a decision`
                      : undefined,
                },
                {
                  label: "Unmatched",
                  value: formatMoney(summary.unreconciled.amount, currency),
                  hint:
                    summary.unreconciled.count > 0
                      ? `${summary.unreconciled.count.toLocaleString("en-US")} receipts to match`
                      : "Everything is matched",
                },
              ]}
            />
            {summary.unreconciled.count > 0 ? (
              <Text color="secondary" size="sm" render={<span />}>
                These receipts are not matched to the bank yet —{" "}
                <Link href="/fees/payments">match them in Fees → Payments</Link>.
              </Text>
            ) : null}
          </div>
        ) : undefined
      }
      viewBar={{
        "aria-label": "Accounting view",
        start: (
          <ViewName
            name="Journal"
            count={
              summary
                ? `${total.toLocaleString("en-US")} entries · balanced at ${formatMoney(summary.debits, currency)}`
                : `${total.toLocaleString("en-US")} entries`
            }
          />
        ),
        end: (
          <>
            <Button
              href={`/v1/accounting/${csv}`}
              download
              variant="ghost"
              size="sm"
              startIcon={<IconDownload size={16} />}
            >
              Download CSV
            </Button>
            <PeriodButton value={list.filters.period} onChange={setPeriod} />
          </>
        ),
        details:
          list.filters.period !== DEFAULT_PERIOD ? (
            <FilterChip
              name="Period"
              label={PERIOD_LABELS[list.filters.period]}
              onClear={() => setPeriod(DEFAULT_PERIOD)}
            />
          ) : undefined,
      }}
      panel={{ open: false, label: "Entry", content: null }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No entries in this period." />
      ) : (
        <JournalTable
          rows={toJournalRows(items)}
          total={total}
          currency={currency}
          hasMore={items.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
