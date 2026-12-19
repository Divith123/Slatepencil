/** The shapes the canteen's answers take on their way to the screens. Money is in minor units. */

import type { Allergen, Diet } from "./diet.js";
import type { CanteenEventKind, LedgerKind, Slot, TopupMethod } from "./ledger.js";
import type { EnrolmentState } from "./pricing.js";

export interface ItemDto {
  id: string;
  name: string;
  slot: Slot;
  price: number;
  allergens: Allergen[];
  diets: Diet[];
  /** Whether someone has gone through the ingredients. */
  checked: boolean;
  /** Whether a meal plan can cover it. */
  planMeal: boolean;
  weekdays: number | null;
  /** How many are left, or null when they are not counted. */
  stock: number | null;
  /** Whether it is on sale. */
  available: boolean;
  retired: boolean;
}

export interface PlanDto {
  id: string;
  name: string;
  slot: Slot;
  price: number;
  weekdays: number | null;
  retired: boolean;
}

export interface EnrolmentDto {
  id: string;
  studentId: string;
  studentName: string;
  admissionNumber: string;
  planName: string;
  slot: Slot;
  price: number;
  weekdays: number | null;
  fromDay: string;
  toDay: string;
  state: EnrolmentState;
  actorName: string;
}

/** A student at the counter: who they are, what they can spend, and what they must not eat. */
export interface PupilDto {
  studentId: string;
  name: string;
  admissionNumber: string;
  className: string;
  balance: number;
  dailyLimit: number | null;
  spentToday: number;
  allergens: Allergen[];
  diets: Diet[];
  /** Slots a plan covers today and has not used yet. */
  coveredToday: Slot[];
}

interface OrderLineDto {
  itemId: string | null;
  name: string;
  slot: Slot;
  unitPrice: number;
  qty: number;
  coveredQty: number;
  lineTotal: number;
}

export interface OrderDto {
  id: string;
  number: number;
  studentId: string | null;
  studentName: string;
  admissionNumber: string;
  className: string;
  day: string;
  at: string;
  total: number;
  status: "paid" | "refunded";
  lines: OrderLineDto[];
  actorName: string;
  refundedAt: string | null;
  refundedByName: string;
  refundReason: string;
}

type DeclineReason = "short" | "limit" | "stock" | "off_menu";

/** What came of an order. A refusal is an answer, not a failure of the request. */
export interface OrderResultDto {
  outcome: "paid" | "blocked" | "declined";
  message: string;
  order: OrderDto | null;
  balance: number | null;
  /** For a refusal on diet: the dishes and why. */
  blocks: { itemId: string; name: string; reasons: string[] }[];
  reason: DeclineReason | null;
  /** For `short`, what the wallet lacks; for `limit`, what the day's limit leaves. Minor units. */
  amount: number | null;
}

export interface TopupResultDto {
  balance: number;
  entry: LedgerEntryDto;
}

export interface WalletDto {
  studentId: string;
  name: string;
  admissionNumber: string;
  className: string;
  balance: number;
  dailyLimit: number | null;
  spentToday: number;
}

export interface LedgerEntryDto {
  id: string;
  at: string;
  kind: LedgerKind;
  delta: number;
  balanceAfter: number;
  studentId: string;
  studentName: string;
  orderNumber: number | null;
  method: TopupMethod | null;
  reference: string;
  note: string;
  actorName: string;
}

export interface DietDto {
  studentId: string;
  name: string;
  admissionNumber: string;
  className: string;
  allergens: Allergen[];
  diets: Diet[];
  note: string;
  updatedAt: string | null;
  updatedByName: string;
}

export interface CanteenEventDto {
  id: string;
  at: string;
  kind: CanteenEventKind;
  summary: string;
  actorName: string;
}

export interface CanteenTodayDto {
  day: string;
  orders: number;
  takings: number;
  /** Sales refused today because a dish was not fit for the student. */
  blocked: number;
  topups: number;
  recent: OrderDto[];
}

/**
 * Where the books disagree with themselves. `recorded` is what the record says and `expected` what
 * the rest of the books make of it; the screen writes the sentence, with money in the institution's
 * currency. An `expected` of null means the other side is missing altogether.
 */
export interface Problem {
  kind:
    | "wallet_total"
    | "ledger_chain"
    | "order_without_charge"
    | "charge_mismatch"
    | "refund_mismatch"
    | "plan_mismatch";
  /** The student, order or plan it is about. */
  subject: string;
  recorded: number;
  expected: number | null;
}

export interface ReconciliationDto {
  day: string;
  /** What came in and went out on the day, by kind of line. */
  movements: { kind: LedgerKind; count: number; amount: number }[];
  /** Top-ups of the day by way of payment, so the cash taken can be counted against the till. */
  topupsByMethod: { method: TopupMethod; count: number; amount: number }[];
  /** What the canteen owes in wallets right now. */
  held: number;
  wallets: number;
  problems: Problem[];
}
