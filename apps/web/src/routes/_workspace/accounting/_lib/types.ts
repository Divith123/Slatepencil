import type { PaymentMethod } from "../../fees/_lib/types";

/**
 * The accounts the fee ledger posts against, as the journal names them. The names are the API's
 * fixed starter chart; an editable chart of accounts is a later slice.
 */
export type AccountId =
  "cash" | "bank" | "receivable" | "revenue" | "discounts" | "refunds" | "salaries" | "withheld";

export const ACCOUNT_LABELS: Record<AccountId, string> = {
  cash: "Cash on hand",
  bank: "Bank account",
  receivable: "Fees receivable",
  revenue: "Fee revenue",
  discounts: "Discounts & concessions",
  refunds: "Refunds paid",
  salaries: "Salaries & wages",
  withheld: "Deductions payable",
};

/** One debit or credit of a journal entry, as the API sends it. */
interface JournalLine {
  account: AccountId;
  side: "debit" | "credit";
  amount: number;
  memo: string;
}

/** One balanced entry the journal derives from a bill, a receipt, a refund or a posted pay run. */
export interface JournalEntry {
  /** The day the money event happened, in the institution's days: `YYYY-MM-DD`. */
  date: string;
  kind: "charge" | "payment" | "refund" | "payroll";
  sourceId: string;
  label: string;
  lines: JournalLine[];
}

/** The entry as a list row holds it: named by the fee record it came from. */
export type JournalEntryView = JournalEntry & { id: string };

/** What produced the entry, as the table tags it. */
export const KIND_LABELS: Record<JournalEntry["kind"], string> = {
  charge: "Charge",
  payment: "Receipt",
  refund: "Refund",
  payroll: "Pay run",
};

/** A journal line as a table row shows it: the entry it belongs to beside it. */
export interface JournalRow {
  id: string;
  date: string;
  kind: JournalEntry["kind"];
  label: string;
  account: AccountId;
  side: JournalLine["side"];
  amount: number;
  memo: string;
}

/** What the period billed, received, refunded and still waits on. */
export interface AccountingSummary {
  currency: string;
  today: string;
  from: string;
  to: string;
  /** What was billed in the period, before concessions. */
  billed: number;
  /** The concessions given inside the bill. */
  discounted: number;
  /** Money received, split by how it was paid. Voided receipts are not here. */
  received: { method: PaymentMethod; count: number; amount: number }[];
  /** Refunds approved in the period. */
  refunded: number;
  /** Refunds asked for and not decided yet, whenever they were asked. */
  pendingRefunds: { count: number; amount: number };
  /** Receipts of the period that were later voided. */
  voided: { count: number; amount: number };
  /** Receipts still waiting to be matched against the bank, whenever they were taken. */
  unreconciled: { count: number; amount: number };
  /** The journal's two sides over the period. They are equal; anything else is a bug. */
  debits: number;
  credits: number;
}

/** One line of the adjustment log: a refund, a voided receipt or a concession. */
export interface Adjustment {
  /** Names the row: the refund's id, or the payment or charge the event happened to. */
  id: string;
  date: string;
  kind: "refund" | "void" | "discount";
  label: string;
  amount: number;
  by: string;
  note: string;
  status?: "pending" | "approved" | "rejected";
}

export const ADJUSTMENT_LABELS: Record<Adjustment["kind"], string> = {
  refund: "Refund",
  void: "Voided receipt",
  discount: "Concession",
};
