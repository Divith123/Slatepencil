import { useState } from "react";

import { Input, Text, useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import {
  FilterChip,
  PeriodButton,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import {
  decideRefund,
  fetchPayments,
  fetchReconciliation,
  reconcilePayment,
  unreconcilePayment,
  voidPayment,
} from "../../_lib/fees-api";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { PERIOD_LABELS, periodRange, type PeriodId } from "@/lib/time/periods";
import {
  METHOD_LABELS,
  type PaymentMethod,
  type PaymentSummary,
  type Receipt,
  type ReconciliationSummary,
  type Refund,
} from "../../_lib/types";
import {
  MethodButton,
  RECEIPT_STATUS_LABELS,
  ReceiptStatusButton,
  type ReceiptStatus,
} from "./payments-controls";
import { PaymentsTable } from "./payments-table";
import { ReceiptPanel } from "./receipt-panel";
import { ReconciliationStrip } from "./reconciliation-strip";
import { useBusy } from "@/lib/ui/busy";

const DEFAULT_FILTERS: {
  method: PaymentMethod | "";
  status: ReceiptStatus;
  period: PeriodId;
  from: string;
  to: string;
} = { method: "", status: "", period: "", from: "", to: "" };

/** The question the view is holding: which receipt is about to change, and how. */
type Pending =
  | { kind: "void"; receipt: Receipt }
  | { kind: "reconcile"; receipt: Receipt }
  | { kind: "unreconcile"; receipt: Receipt }
  | { kind: "approve"; receipt: Receipt; refund: Refund }
  | { kind: "reject"; receipt: Receipt; refund: Refund };

const TITLES: Record<Pending["kind"], string> = {
  void: "Void payment",
  reconcile: "Reconcile receipt",
  unreconcile: "Undo match",
  approve: "Approve refund",
  reject: "Decline refund",
};

const LABELS: Record<Pending["kind"], string> = {
  void: "Void payment",
  reconcile: "Reconcile",
  unreconcile: "Undo match",
  approve: "Approve refund",
  reject: "Decline refund",
};

export function PaymentsView({
  initial,
  reconciliation,
  canEdit,
  canDelete,
  memberId,
}: {
  initial: {
    payments: PaymentSummary[];
    total: number;
    collected: number;
    currency: string;
    today: string;
  };
  reconciliation: ReconciliationSummary;
  canEdit: boolean;
  canDelete: boolean;
  /** Who is reading, so a refund they raised themselves is not offered to them for approval. */
  memberId: string;
}) {
  const { enqueueToast } = useToast();
  const fail = useFailureToast();
  const list = usePagedList({
    initial: {
      items: initial.payments,
      total: initial.total,
      meta: { collected: initial.collected },
    },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchPayments,
    failure: "The payments could not be loaded.",
  });
  const {
    panel: openId,
    setPanel: setOpenId,
    shown: shownId,
    closePanel,
  } = useRecordPanel<string>();
  const [summary, setSummary] = useState(reconciliation);
  const [updated, setUpdated] = useState<Receipt | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [reason, setReason] = useState("");
  const [reference, setReference] = useState("");
  const [note, setNote] = useState("");
  const [busy, runBusy] = useBusy();

  const { items, total, query } = list;
  const { currency, today } = initial;
  const filtered =
    query.q !== "" || query.method !== "" || query.status !== "" || query.period !== "";
  const empty = total === 0 && !filtered && !list.loading;
  const collected = list.meta?.collected ?? initial.collected;

  const thisWeek =
    summary.week.count > 0
      ? ` · ${formatMoney(summary.week.amount, currency)} awaiting reconciliation this week`
      : "";
  const refunds =
    summary.pendingRefunds.count > 0
      ? ` · ${summary.pendingRefunds.count.toLocaleString("en-US")} ${summary.pendingRefunds.count === 1 ? "refund" : "refunds"} to answer`
      : "";

  /** Puts a changed receipt on its row, in the panel and in the week's figures at once. */
  function apply(next: Receipt) {
    setUpdated(next);
    list.patch(next);
    void list.reload();
    void refreshSummary();
  }

  async function refreshSummary() {
    try {
      setSummary(await fetchReconciliation());
    } catch (failure) {
      fail(failure);
    }
  }

  async function confirmPending() {
    if (!pending) return;
    const { kind, receipt } = pending;
    await runBusy(async () => {
      try {
        const next =
          kind === "void"
            ? await voidPayment(receipt.id, reason.trim())
            : kind === "reconcile"
              ? await reconcilePayment(receipt.id, reference.trim())
              : kind === "unreconcile"
                ? await unreconcilePayment(receipt.id)
                : await decideRefund(
                    pending.refund.id,
                    kind === "approve" ? "approve" : "reject",
                    note.trim(),
                  );
        const said =
          kind === "void"
            ? `${receiptLabel(next.receiptNumber)} voided`
            : kind === "reconcile"
              ? `${receiptLabel(next.receiptNumber)} reconciled`
              : kind === "unreconcile"
                ? `${receiptLabel(next.receiptNumber)} no longer reconciled`
                : kind === "approve"
                  ? `Refund of ${formatMoney(pending.refund.amount, next.currency)} approved`
                  : "Refund declined";
        setPending(null);
        setReason("");
        setReference("");
        setNote("");
        apply(next);
        enqueueToast({ variant: "success", children: said, duration: 2500 });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const body = pending ? (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
      <Text color="secondary">{pendingBody(pending)}</Text>
      {pending.kind === "void" ? (
        <Input
          autoComplete="off"
          aria-label="Reason for voiding"
          placeholder="Why is this payment being voided?"
          value={reason}
          onValueChange={setReason}
        />
      ) : null}
      {pending.kind === "reconcile" ? (
        <Input
          autoComplete="off"
          aria-label="What it was matched against"
          placeholder="Bank line, deposit or till count (optional)"
          value={reference}
          onValueChange={setReference}
        />
      ) : null}
      {pending.kind === "reject" ? (
        <Input
          autoComplete="off"
          aria-label="Note for whoever asked"
          placeholder="Note for whoever asked (optional)"
          value={note}
          onValueChange={setNote}
        />
      ) : null}
    </div>
  ) : (
    ""
  );

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            mascot="hamster"
            title="No payments yet"
            description="Receipts appear here as fees are collected."
          />
        ) : undefined
      }
      lead={<ReconciliationStrip summary={summary} currency={currency} />}
      viewBar={{
        "aria-label": "Payments view",
        start: (
          <ViewName
            name="All receipts"
            count={`${total.toLocaleString("en-US")} · ${formatMoney(collected, currency)} collected${thisWeek}${refunds}`}
          />
        ),
        end: (
          <>
            <RecordSearch
              label="Search payments"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <PeriodButton
              allTime
              value={list.filters.period}
              onChange={(period) =>
                list.setFilters((current) => ({
                  ...current,
                  period,
                  ...periodRange(period, today),
                }))
              }
            />
            <MethodButton
              value={list.filters.method}
              onChange={(method) => list.setFilter("method", method)}
            />
            <ReceiptStatusButton
              value={list.filters.status}
              onChange={(status) => list.setFilter("status", status)}
            />
          </>
        ),
        details: filtered ? (
          <>
            {query.period !== "" ? (
              <FilterChip
                name="Date"
                label={PERIOD_LABELS[query.period]}
                onClear={() =>
                  list.setFilters((current) => ({ ...current, period: "", from: "", to: "" }))
                }
              />
            ) : null}
            {query.method !== "" ? (
              <FilterChip
                name="Method"
                label={METHOD_LABELS[query.method]}
                onClear={() => list.setFilter("method", "")}
              />
            ) : null}
            {query.status !== "" ? (
              <FilterChip
                name="Status"
                label={RECEIPT_STATUS_LABELS[query.status]}
                onClear={() => list.setFilter("status", "")}
              />
            ) : null}
          </>
        ) : undefined,
      }}
      panel={{
        open: openId !== null,
        label: "Receipt",
        content: shownId ? (
          <ReceiptPanel
            key={shownId}
            paymentId={shownId}
            receipt={updated}
            canEdit={canEdit}
            canDelete={canDelete}
            memberId={memberId}
            onVoid={(receipt) => setPending({ kind: "void", receipt })}
            onReconcile={(receipt) => setPending({ kind: "reconcile", receipt })}
            onUnreconcile={(receipt) => setPending({ kind: "unreconcile", receipt })}
            onDecide={(receipt, refund, decision) =>
              setPending(
                decision === "approve"
                  ? { kind: "approve", receipt, refund }
                  : { kind: "reject", receipt, refund },
              )
            }
            onChanged={apply}
            onClose={closePanel}
          />
        ) : null,
      }}
      confirm={{
        open: pending !== null,
        title: pending ? TITLES[pending.kind] : "",
        body,
        confirmLabel: pending ? LABELS[pending.kind] : "",
        tone: pending?.kind === "void" ? "danger" : "accent",
        busy,
        confirmDisabled: pending?.kind === "void" ? reason.trim().length < 3 : false,
        onCancel: () => {
          setPending(null);
          setReason("");
          setReference("");
          setNote("");
        },
        onConfirm: () => void confirmPending(),
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No payments match this search." />
      ) : (
        <PaymentsTable
          payments={items}
          total={total}
          currency={currency}
          openId={openId}
          hasMore={items.length < total}
          pending={list.loading}
          onOpen={setOpenId}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}

/** What the reader is being asked to confirm, for the kind of change on offer. */
function pendingBody(pending: Pending): string {
  const { kind, receipt } = pending;
  const number = receiptLabel(receipt.receiptNumber);
  if (kind === "void") {
    return `${number} for ${formatMoney(receipt.amount, receipt.currency)} will be cancelled and its dues come back. The receipt stays on file.`;
  }
  if (kind === "reconcile") {
    return `${number} for ${formatMoney(receipt.amount, receipt.currency)} will be marked as matched against the bank, a deposit or the till count.`;
  }
  if (kind === "unreconcile") {
    return `${number} will come back out of the reconciled pile and show as unmatched.`;
  }
  const back = formatMoney(pending.refund.amount, receipt.currency);
  if (kind === "approve") {
    return `${back} will go back to ${receipt.studentName} against ${number}, out of the ${formatMoney(receipt.refundable, receipt.currency)} this receipt can still give back.`;
  }
  return `${back} will not go back, and ${receipt.studentName}'s dues stay as they are.`;
}
