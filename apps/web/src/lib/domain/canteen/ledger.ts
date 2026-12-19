/**
 * The money rules of the canteen. Every amount is a whole number of minor units (cents, paise), a
 * wallet belongs to one person, and a wallet's balance is what its ledger adds up to, never a
 * figure kept anywhere else. This file says what a ledger line may be and whether a sale may go
 * through; it reads no clock and no database.
 */

export const CANTEEN_LIMITS = {
  itemNameMax: 80,
  planNameMax: 80,
  noteMax: 200,
  referenceMax: 60,
  dietNoteMax: 300,
  keyMax: 64,
  maxLines: 30,
  maxQty: 20,
  /** The most one line of the ledger may move, in minor units. */
  maxAmount: 100_000_000,
  /** The most a wallet may hold, in minor units. */
  maxBalance: 1_000_000_000,
  maxStock: 100_000,
  /** The fewest letters a search may start from, so the counter cannot browse the register. */
  lookupMin: 2,
  lookupMax: 8,
  pageMax: 100,
  /** The longest a meal plan can run, in days. */
  planDaysMax: 400,
} as const;

export const SLOTS = ["breakfast", "lunch", "snack", "dinner"] as const;
export type Slot = (typeof SLOTS)[number];

export const SLOT_LABELS: Record<Slot, string> = {
  breakfast: "Breakfast",
  lunch: "Lunch",
  snack: "Snack",
  dinner: "Dinner",
};

/** How money reached the counter. Cheques are left out: a counter does not wait for one to clear. */
export const TOPUP_METHODS = ["cash", "card", "online", "bank-transfer", "other"] as const;
export type TopupMethod = (typeof TOPUP_METHODS)[number];

export const TOPUP_METHOD_LABELS: Record<TopupMethod, string> = {
  cash: "Cash",
  card: "Card",
  online: "Online",
  "bank-transfer": "Bank transfer",
  other: "Other",
};

/**
 * What a line of the ledger can be. `topup` and `refund` put money in, `purchase` and `plan` take
 * it out, and `adjustment` is a correction by someone who may make one, in either direction.
 */
export const LEDGER_KINDS = ["topup", "purchase", "refund", "plan", "adjustment"] as const;
export type LedgerKind = (typeof LEDGER_KINDS)[number];

export const LEDGER_KIND_LABELS: Record<LedgerKind, string> = {
  topup: "Top-up",
  purchase: "Purchase",
  refund: "Refund",
  plan: "Meal plan",
  adjustment: "Adjustment",
};

/** Whether a movement is one this kind of line can be: whole, not nothing, and the right way. */
export function deltaFits(kind: LedgerKind, delta: number): boolean {
  if (!Number.isSafeInteger(delta) || delta === 0) return false;
  if (Math.abs(delta) > CANTEEN_LIMITS.maxAmount) return false;
  if (kind === "topup" || kind === "refund") return delta > 0;
  if (kind === "purchase" || kind === "plan") return delta < 0;
  return true;
}

/** The balance after a movement, or null when it would leave the wallet below nothing or over its cap. */
export function balanceAfter(balance: number, delta: number): number | null {
  const next = balance + delta;
  if (!Number.isSafeInteger(next) || next < 0 || next > CANTEEN_LIMITS.maxBalance) return null;
  return next;
}

export interface WalletNow {
  balance: number;
  /** The most that may be spent in a day, or null for no limit. */
  dailyLimit: number | null;
  /** What was spent today and not refunded. */
  spentToday: number;
}

export type SaleVerdict =
  | { ok: true }
  | { ok: false; reason: "short"; missing: number }
  | { ok: false; reason: "limit"; left: number };

/**
 * Whether a wallet can pay. The daily limit comes first: topping up does not lift it, so telling
 * someone to top up when the limit is what stands in the way would send them round in a circle. A
 * sale that costs nothing, because a meal plan covers it, is always fine.
 */
export function decideSale(wallet: WalletNow, total: number): SaleVerdict {
  if (total <= 0) return { ok: true };
  if (wallet.dailyLimit !== null && wallet.spentToday + total > wallet.dailyLimit) {
    return { ok: false, reason: "limit", left: Math.max(0, wallet.dailyLimit - wallet.spentToday) };
  }
  if (wallet.balance < total)
    return { ok: false, reason: "short", missing: total - wallet.balance };
  return { ok: true };
}

/** The kinds of line the canteen's own log can hold: what was refused, changed or corrected. */
export const CANTEEN_EVENT_KINDS = [
  "sale.blocked",
  "order.refunded",
  "wallet.adjusted",
  "wallet.limit",
  "plan.enrolled",
  "plan.cancelled",
  "diet.changed",
  "item.saved",
  "item.retired",
  "plan.saved",
  "plan.retired",
] as const;
export type CanteenEventKind = (typeof CANTEEN_EVENT_KINDS)[number];

export const CANTEEN_EVENT_LABELS: Record<CanteenEventKind, string> = {
  "sale.blocked": "Sale refused for diet",
  "order.refunded": "Order refunded",
  "wallet.adjusted": "Wallet adjusted",
  "wallet.limit": "Daily limit changed",
  "plan.enrolled": "Meal plan started",
  "plan.cancelled": "Meal plan cancelled",
  "diet.changed": "Diet record changed",
  "item.saved": "Menu item saved",
  "item.retired": "Menu item retired",
  "plan.saved": "Meal plan saved",
  "plan.retired": "Meal plan retired",
};
