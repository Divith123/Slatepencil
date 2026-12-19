import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { PeriodId } from "@/lib/time/periods";
import type {
  Charge,
  ChargeRun,
  DueRow,
  DueSort,
  DueStatus,
  FeeItem,
  FeeSummary,
  Ledger,
  PaymentMethod,
  PaymentSummary,
  Receipt,
  ReconciliationSummary,
} from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;

const send = apiArea("/v1/fees", FALLBACK);

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;

export interface DueQuery {
  q: string;
  classId: string;
  status: DueStatus;
  sort: DueSort;
}

/** A row of the dues list as the API sends it: the student's id is `studentId`. */
type DueRowResponse = Omit<DueRow, "id"> & { studentId: string };

/** The row, which a list opens by its `id`: here the student's. */
export const toDueRow = (row: DueRowResponse): DueRow => Object.assign(row, { id: row.studentId });

export async function fetchDues(
  query: DueQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<DueRow>> {
  const { q, classId, status, sort } = query;
  const response = await send(
    `/dues?${pageQuery({ q, classId, status, sort }, PAGE_SIZE, offset)}`,
    {
      signal,
    },
  );
  const page = (await response.json()) as { dues: DueRowResponse[]; total: number };
  return { items: page.dues.map(toDueRow), total: page.total };
}

export async function fetchSummary(): Promise<FeeSummary> {
  return (await (await send("/summary")).json()) as FeeSummary;
}

export async function fetchLedger(studentId: string): Promise<Ledger> {
  return (await (await send(`/students/${id(studentId)}`)).json()) as Ledger;
}

export interface ChargeInput {
  name?: string;
  amount?: number;
  dueDate?: string;
  discount?: number;
  discountNote?: string;
}

/** A charge ready to be raised: it has everything but the optional discount. */
export type NewCharge = Required<Pick<ChargeInput, "name" | "amount" | "dueDate">> & ChargeInput;

export async function createCharges(studentIds: string[], input: NewCharge): Promise<number> {
  const response = await send("/charges", { method: "POST", body: json({ studentIds, ...input }) });
  return ((await response.json()) as { created: number }).created;
}

export async function updateCharge(chargeId: string, changes: ChargeInput): Promise<Charge> {
  const response = await send(`/charges/${id(chargeId)}`, {
    method: "PATCH",
    body: json(changes),
  });
  return ((await response.json()) as { charge: Charge }).charge;
}

export async function removeCharge(chargeId: string): Promise<void> {
  await send(`/charges/${id(chargeId)}`, { method: "DELETE" });
}

export interface PaymentQuery {
  q: string;
  method: PaymentMethod | "";
  status: "" | "valid" | "voided";
  /** Which period picker entry is on; the dates below follow from it. */
  period: PeriodId;
  from: string;
  to: string;
}

export async function fetchPayments(
  query: PaymentQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<PaymentSummary, { collected: number }>> {
  const { q, method, status, from, to } = query;
  const response = await send(
    `/payments?${pageQuery({ q, method, status, from, to }, PAGE_SIZE, offset)}`,
    { signal },
  );
  const page = (await response.json()) as {
    payments: PaymentSummary[];
    total: number;
    collected: number;
  };
  return { items: page.payments, total: page.total, meta: { collected: page.collected } };
}

export interface PaymentInput {
  studentId: string;
  amount: number;
  method: PaymentMethod;
  paidOn: string;
  reference: string;
  note: string;
  /** The charges to settle; leave out to settle the oldest dues first. */
  chargeIds?: string[];
  /** Marks this attempt, so a retried send records the payment it already did rather than twice. */
  clientRequestId?: string;
}

export async function recordPayment(input: PaymentInput): Promise<Receipt> {
  const response = await send("/payments", { method: "POST", body: json(input) });
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

export async function fetchReceipt(paymentId: string): Promise<Receipt> {
  const response = await send(`/payments/${id(paymentId)}`);
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

export async function voidPayment(paymentId: string, reason: string): Promise<Receipt> {
  const response = await send(`/payments/${id(paymentId)}/void`, {
    method: "POST",
    body: json({ reason }),
  });
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

/** Money the institution holds that someone has asked to be sent back. */
export async function requestRefund(
  paymentId: string,
  amount: number,
  reason: string,
): Promise<Receipt> {
  const response = await send(`/payments/${id(paymentId)}/refunds`, {
    method: "POST",
    body: json({ amount, reason }),
  });
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

/** The answer to a refund. The person who raised it cannot be the one who answers. */
export async function decideRefund(
  refundId: string,
  decision: "approve" | "reject",
  note: string,
): Promise<Receipt> {
  const response = await send(`/refunds/${id(refundId)}/decision`, {
    method: "POST",
    body: json({ decision, note }),
  });
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

export async function reconcilePayment(paymentId: string, reference: string): Promise<Receipt> {
  const response = await send(`/payments/${id(paymentId)}/reconcile`, {
    method: "POST",
    body: json({ reference }),
  });
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

export async function unreconcilePayment(paymentId: string): Promise<Receipt> {
  const response = await send(`/payments/${id(paymentId)}/reconcile`, { method: "DELETE" });
  return ((await response.json()) as { receipt: Receipt }).receipt;
}

export async function fetchReconciliation(): Promise<ReconciliationSummary> {
  return (await (await send("/reconciliation")).json()) as ReconciliationSummary;
}

export async function fetchFeeItems(): Promise<FeeItem[]> {
  return ((await (await send("/items")).json()) as { items: FeeItem[] }).items;
}

export interface FeeItemInput {
  name?: string;
  amount?: number;
  dueDate?: string;
  classId?: string | null;
}

export async function createFeeItems(
  input: Required<Pick<FeeItemInput, "name" | "amount" | "dueDate">> & { classIds?: string[] },
): Promise<FeeItem[]> {
  const response = await send("/items", { method: "POST", body: json(input) });
  return ((await response.json()) as { items: FeeItem[] }).items;
}

export async function updateFeeItem(itemId: string, changes: FeeItemInput): Promise<FeeItem> {
  const response = await send(`/items/${id(itemId)}`, {
    method: "PATCH",
    body: json(changes),
  });
  return ((await response.json()) as { item: FeeItem }).item;
}

export async function removeFeeItem(itemId: string): Promise<void> {
  await send(`/items/${id(itemId)}`, { method: "DELETE" });
}

export async function chargeStudents(itemId: string, dryRun: boolean): Promise<ChargeRun> {
  const response = await send(`/items/${id(itemId)}/charge`, {
    method: "POST",
    body: json({ dryRun }),
  });
  return (await response.json()) as ChargeRun;
}
