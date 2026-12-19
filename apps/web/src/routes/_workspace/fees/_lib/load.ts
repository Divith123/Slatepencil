import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE, toDueRow } from "./fees-api";
import type {
  DueRow,
  FeeItem,
  FeeSummary,
  PaymentSummary,
  Receipt,
  ReconciliationSummary,
} from "./types";

export const loadFeeSummary = () =>
  readFromApi<FeeSummary | null>("/v1/fees/summary", (p) => p as unknown as FeeSummary, null);

/** The first page of the dues list, the biggest balances first, as the page opens. */
export const loadDues = () =>
  readFromApi<{ dues: DueRow[]; total: number; currency: string }>(
    `/v1/fees/dues?sort=balance&limit=${PAGE_SIZE}`,
    (payload) => ({
      dues: ((payload.dues as Parameters<typeof toDueRow>[0][]) ?? []).map(toDueRow),
      total: Number(payload.total) || 0,
      currency: String(payload.currency ?? "USD"),
    }),
    { dues: [], total: 0, currency: "USD" },
  );

/** The first page of receipts, newest first. */
export const loadPayments = () =>
  readFromApi<{
    payments: PaymentSummary[];
    total: number;
    collected: number;
    currency: string;
    today: string;
  }>(
    `/v1/fees/payments?limit=${PAGE_SIZE}`,
    (payload) => ({
      payments: (payload.payments as PaymentSummary[]) ?? [],
      total: Number(payload.total) || 0,
      collected: Number(payload.collected) || 0,
      currency: String(payload.currency ?? "USD"),
      today: String(payload.today ?? ""),
    }),
    { payments: [], total: 0, collected: 0, currency: "USD", today: "" },
  );

export const loadFeeItems = () =>
  readFromApi<FeeItem[]>("/v1/fees/items", (p) => (p.items as FeeItem[]) ?? [], []);

/** One receipt, or `null` when there is none by that id (or the viewer may not see it). */
export const loadReceipt = (id: string) =>
  readFromApi<Receipt | null>(
    `/v1/fees/payments/${encodeURIComponent(id)}`,
    (p) => (p.receipt as Receipt) ?? null,
    null,
  );

/** One figure the reconciliation summary sends: how many receipts, and for how much. */
const figureOf = (value: unknown): { count: number; amount: number } => {
  const row = value as { count?: unknown; amount?: unknown } | undefined;
  return { count: Number(row?.count) || 0, amount: Number(row?.amount) || 0 };
};

/** What has not been matched to the bank this week, as the payments page opens. */
export const loadReconciliation = () =>
  readFromApi<ReconciliationSummary>(
    "/v1/fees/reconciliation",
    (payload) => ({
      currency: String(payload.currency ?? "USD"),
      today: String(payload.today ?? ""),
      weekFrom: String(payload.weekFrom ?? ""),
      weekTo: String(payload.weekTo ?? ""),
      unreconciled: figureOf(payload.unreconciled),
      week: figureOf(payload.week),
      pendingRefunds: figureOf(payload.pendingRefunds),
    }),
    {
      currency: "USD",
      today: "",
      weekFrom: "",
      weekTo: "",
      unreconciled: { count: 0, amount: 0 },
      week: { count: 0, amount: 0 },
      pendingRefunds: { count: 0, amount: 0 },
    },
  );
