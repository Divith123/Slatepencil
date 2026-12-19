import { useState } from "react";

import { IconFilter, ViewBarPicker, useToast } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney } from "@/lib/domain/money";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import { fetchLoans, renewLoan, returnLoan } from "../../_lib/library-api";
import { LOAN_STATUS_LABELS, type Loan, type LoanStatus } from "../../_lib/types";
import { IssueLoanPanel } from "./issue-loan-panel";
import { LoanPanel } from "./loan-panel";
import { LoansTable } from "./loans-table";
import { useBusy } from "@/lib/ui/busy";

const DEFAULT_FILTERS = { q: "", status: "" };

const STATUS_OPTIONS: { id: LoanStatus | ""; label: string }[] = [
  { id: "", label: "All loans" },
  ...(Object.keys(LOAN_STATUS_LABELS) as LoanStatus[]).map((id) => ({
    id,
    label: LOAN_STATUS_LABELS[id],
  })),
];

function StatusButton({ value, onChange }: { value: string; onChange: (next: string) => void }) {
  return (
    <ViewBarPicker
      label="Status"
      title="Status"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={STATUS_OPTIONS}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(String(next))}
    />
  );
}

type Panel = { kind: "issue" } | { kind: "loan"; id: string } | null;

/** The copies with families: who has what, when it is due, and what came back late. */
export function LoansView({
  initial,
  canWrite,
  currency,
  maxRenewals,
}: {
  initial: { loans: Loan[]; total: number };
  canWrite: boolean;
  currency: string;
  maxRenewals: number;
}) {
  const fail = useFailureToast();
  const formatDate = useFormatDate();
  const { enqueueToast } = useToast();
  const list = usePagedList({
    initial: { items: initial.loans, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchLoans,
    failure: "The loans could not be loaded.",
  });
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(null);
  const [returning, setReturning] = useState<Loan | null>(null);
  const [busy, runBusy] = useBusy();

  const { items, total, query } = list;
  const filtered = query.q !== "" || query.status !== "";
  const empty = total === 0 && !filtered && !list.loading;
  const open = shown?.kind === "loan" ? (items.find((one) => one.id === shown.id) ?? null) : null;

  async function confirmReturn() {
    if (!returning) return;
    await runBusy(async () => {
      try {
        await returnLoan(returning.id);
        list.reload();
        enqueueToast({
          variant: "success",
          children:
            returning.fineAmount > 0
              ? `Back. A fine of ${formatMoney(returning.fineAmount, currency)} is owed.`
              : "Back on the shelf.",
          duration: 3000,
        });
        setReturning(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  async function renew(loan: Loan) {
    await runBusy(async () => {
      try {
        const next = await renewLoan(loan.id);
        list.reload();
        enqueueToast({
          variant: "success",
          children: `Renewed. Due back ${formatDate(next.dueOn)}.`,
          duration: 3000,
        });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <RecordListLayout
        actions={
          canWrite ? (
            <NewRecordButton label="Issue a copy" onClick={() => setPanel({ kind: "issue" })} />
          ) : undefined
        }
        empty={
          empty ? (
            <EmptyList
              mascot="raccoon"
              title="No copies out"
              description="When someone borrows a book it appears here with the day it is due back."
            />
          ) : undefined
        }
        viewBar={{
          "aria-label": "Loans view",
          start: <ViewName name="All loans" count={total.toLocaleString("en-US")} />,
          end: (
            <>
              <RecordSearch
                label="Search loans"
                value={list.searchText}
                onChange={list.setSearchText}
              />
              <StatusButton
                value={query.status}
                onChange={(next) => list.setFilter("status", next)}
              />
            </>
          ),
          details:
            query.status !== "" ? (
              <FilterChip
                name="Status"
                label={LOAN_STATUS_LABELS[query.status as LoanStatus] ?? query.status}
                onClear={() => list.setFilter("status", "")}
              />
            ) : undefined,
        }}
        panel={{
          open: panel !== null,
          label: shown?.kind === "issue" ? "Issue a copy" : "Loan",
          content:
            shown?.kind === "issue" ? (
              <IssueLoanPanel
                key="issue"
                onIssued={() => void list.reload()}
                onClose={closePanel}
              />
            ) : open ? (
              <LoanPanel
                key={open.id}
                loan={open}
                canWrite={canWrite}
                currency={currency}
                maxRenewals={maxRenewals}
                busy={busy}
                onRenew={(loan) => void renew(loan)}
                onReturn={(loan) => setReturning(loan)}
                onClose={closePanel}
              />
            ) : null,
        }}
      >
        {items.length === 0 && !list.loading ? (
          <ListFallback error={list.error} noMatch="No loans match this search." />
        ) : (
          <LoansTable
            loans={items}
            total={total}
            openId={panel?.kind === "loan" ? panel.id : null}
            hasMore={items.length < total}
            canWrite={canWrite}
            currency={currency}
            pending={list.loading}
            onOpen={(id) => setPanel({ kind: "loan", id })}
            onReturn={(loan) => setReturning(loan)}
            onEndReached={list.loadMore}
          />
        )}
      </RecordListLayout>
      <ConfirmDialog
        open={returning !== null}
        title="Take this copy back?"
        body={
          returning && returning.fineAmount > 0
            ? `A fine of ${formatMoney(returning.fineAmount, currency)} is owed for being late.`
            : "It goes straight back on the shelf."
        }
        confirmLabel="Take back"
        busy={busy}
        onCancel={() => setReturning(null)}
        onConfirm={() => void confirmReturn()}
      />
    </>
  );
}
