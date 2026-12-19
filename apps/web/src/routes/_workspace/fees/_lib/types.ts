import type { Institution } from "@/routes/_components/layout/print-sheet";

export type PaymentMethod = "cash" | "cheque" | "bank-transfer" | "card" | "online" | "other";
export type ChargeStatus = "paid" | "partial" | "unpaid" | "overdue";

export const METHOD_LABELS: Record<PaymentMethod, string> = {
  cash: "Cash",
  cheque: "Cheque",
  "bank-transfer": "Bank transfer",
  card: "Card",
  online: "Online",
  other: "Other",
};

export const METHODS = Object.keys(METHOD_LABELS) as PaymentMethod[];

export interface FeeSummary {
  currency: string;
  /** Today in the institution's time zone, `YYYY-MM-DD`. */
  today: string;
  charged: number;
  collected: number;
  due: number;
  overdue: number;
  studentsOwing: number;
  collectedToday: number;
}

/** A billed student and what they owe, as a row of the dues list. */
export interface DueRow {
  /** The student's id; it is what the row is opened by. */
  id: string;
  firstName: string;
  lastName: string;
  admissionNumber: string | null;
  classId: string | null;
  className: string | null;
  sectionName: string | null;
  charged: number;
  paid: number;
  balance: number;
  overdue: number;
  nextDue: string | null;
  status: "overdue" | "due" | "paid";
}

export type DueSort = "balance" | "name" | "due";
export type DueStatus = "" | "due" | "overdue" | "paid";

export interface Charge {
  id: string;
  studentId: string;
  feeItemId: string | null;
  name: string;
  amount: number;
  discount: number;
  discountNote: string;
  dueDate: string;
  paid: number;
  balance: number;
  status: ChargeStatus;
}

export interface PaymentSummary {
  id: string;
  receiptNumber: number;
  studentId: string | null;
  studentName: string;
  admissionNumber: string;
  className: string;
  amount: number;
  method: PaymentMethod;
  paidOn: string;
  reference: string;
  receivedByName: string;
  voidedAt: string | null;
  /** The day it was matched against the bank, in the institution's time zone, or null. */
  reconciledOn: string | null;
}

export type RefundStatus = "pending" | "approved" | "rejected";

/** Money asked back on a receipt, waiting for a second person to answer. */
export interface Refund {
  id: string;
  amount: number;
  reason: string;
  status: RefundStatus;
  raisedById: string | null;
  raisedByName: string;
  raisedOn: string;
  decidedById: string | null;
  decidedByName: string;
  decidedOn: string | null;
  decisionNote: string;
}

export const REFUND_STATUS_LABELS: Record<RefundStatus, string> = {
  pending: "Waiting",
  approved: "Approved",
  rejected: "Declined",
};

/** The money that has not been matched to the bank, and what is waiting on someone. */
export interface ReconciliationSummary {
  currency: string;
  /** Today in the institution's time zone, `YYYY-MM-DD`. */
  today: string;
  weekFrom: string;
  weekTo: string;
  unreconciled: { count: number; amount: number };
  week: { count: number; amount: number };
  pendingRefunds: { count: number; amount: number };
}

export interface Ledger {
  currency: string;
  today: string;
  student: {
    id: string;
    firstName: string;
    lastName: string;
    admissionNumber: string | null;
    classId: string | null;
    className: string | null;
    sectionName: string | null;
    guardianName: string | null;
    guardianPhone: string | null;
  };
  charges: Charge[];
  payments: PaymentSummary[];
}

export interface Receipt extends PaymentSummary {
  currency: string;
  note: string;
  voidedByName: string;
  voidReason: string;
  /** The date it was voided, in the institution's time zone, `YYYY-MM-DD`. */
  voidedOn: string | null;
  /** Who matched this receipt to the bank, and what it was matched against. */
  reconciledByName: string;
  reconcileReference: string;
  /** Refunds raised on this receipt, the oldest first. */
  refunds: Refund[];
  /** What of this receipt can still be refunded. */
  refundable: number;
  lines: { description: string; amount: number }[];
  institution: Institution;
}

export interface FeeItem {
  id: string;
  name: string;
  classId: string | null;
  className: string | null;
  amount: number;
  dueDate: string;
  charged: number;
}

export interface ChargeRun {
  students: number;
  charged: number;
  skipped: number;
}
