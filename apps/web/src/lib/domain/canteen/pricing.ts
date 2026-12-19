/**
 * What an order costs once meal plans are taken into account, and the rules for a meal plan's
 * dates. A plan covers one portion of one meal slot a day, so a student who has paid for lunch is
 * not charged for it again at the counter, and cannot be handed a second free one.
 */

import { isDay } from "../calendar/calendar.js";
import { onWeekdays } from "../calendar/week.js";
import { CANTEEN_LIMITS, type Slot } from "./ledger.js";

export interface OrderLineInput {
  itemId: string;
  name: string;
  slot: Slot;
  /** In minor units. */
  unitPrice: number;
  qty: number;
  /** Whether a meal plan can cover this dish. */
  planMeal: boolean;
}

/** A plan that is running for a student on a day. */
export interface Cover {
  enrolmentId: string;
  slot: Slot;
  fromDay: string;
  toDay: string;
  weekdays: number | null;
}

interface PricedLine extends OrderLineInput {
  /** Portions the plan paid for: none, or one. */
  coveredQty: 0 | 1;
  enrolmentId: string | null;
  lineTotal: number;
}

export interface PricedOrder {
  lines: PricedLine[];
  /** What the wallet is charged. */
  total: number;
  /** The slots a plan covered in this order, so they can be marked as used for the day. */
  coveredSlots: Slot[];
}

/** Whether a plan is in force on a day. */
export const coversDay = (cover: Cover, day: string): boolean =>
  day >= cover.fromDay && day <= cover.toDay && onWeekdays(cover.weekdays, day);

/**
 * Why an order cannot be taken at all, or null. A dish appears once, with a quantity, so the same
 * dish cannot be split over two lines to be covered twice.
 */
export function orderProblem(
  lines: readonly Pick<OrderLineInput, "itemId" | "qty">[],
): string | null {
  if (lines.length === 0) return "Add something to the order.";
  if (lines.length > CANTEEN_LIMITS.maxLines) {
    return `An order holds at most ${CANTEEN_LIMITS.maxLines} different dishes.`;
  }
  const seen = new Set<string>();
  for (const line of lines) {
    if (!Number.isInteger(line.qty) || line.qty < 1 || line.qty > CANTEEN_LIMITS.maxQty) {
      return `Order between 1 and ${CANTEEN_LIMITS.maxQty} of a dish.`;
    }
    if (seen.has(line.itemId))
      return "Each dish goes on the order once; change its quantity instead.";
    seen.add(line.itemId);
  }
  return null;
}

/**
 * Prices an order. For each slot a plan covers on this day, and which has not been used yet today,
 * the first plan dish in the order in that slot has one portion paid for. `usedSlots` are the slots
 * an earlier order today already used.
 */
export function priceLines(
  lines: readonly OrderLineInput[],
  covers: readonly Cover[],
  day: string,
  usedSlots: readonly Slot[],
): PricedOrder {
  const taken = new Set<Slot>(usedSlots);
  const coveredSlots: Slot[] = [];
  const priced = lines.map((line): PricedLine => {
    const cover = covers.find((one) => one.slot === line.slot && coversDay(one, day));
    const uses = line.planMeal && cover !== undefined && !taken.has(line.slot);
    if (uses) {
      taken.add(line.slot);
      coveredSlots.push(line.slot);
    }
    const coveredQty = uses ? 1 : 0;
    return {
      ...line,
      coveredQty,
      enrolmentId: uses ? cover.enrolmentId : null,
      lineTotal: line.unitPrice * (line.qty - coveredQty),
    };
  });
  return {
    lines: priced,
    total: priced.reduce((sum, line) => sum + line.lineTotal, 0),
    coveredSlots,
  };
}

export interface Period {
  fromDay: string;
  toDay: string;
}

export const periodsOverlap = (a: Period, b: Period): boolean =>
  a.fromDay <= b.toDay && b.fromDay <= a.toDay;

/** Whole days from one day to another, both included. */
function daysIn(period: Period): number {
  const from = Date.parse(`${period.fromDay}T00:00:00Z`);
  const to = Date.parse(`${period.toDay}T00:00:00Z`);
  return Math.round((to - from) / 86_400_000) + 1;
}

/**
 * Why a student cannot start a meal plan for these dates, or null. It cannot start in the past, so
 * no one is charged for days already gone, and it cannot overlap another plan for the same slot,
 * so no one pays twice for one meal.
 */
export function enrolmentProblem(
  period: Period,
  today: string,
  sameSlot: readonly Period[],
): string | null {
  if (!isDay(period.fromDay) || !isDay(period.toDay))
    return "Give the first and last day of the plan.";
  if (period.fromDay < today) return "A plan cannot start on a day that has passed.";
  if (period.toDay < period.fromDay) return "The plan cannot end before it starts.";
  if (daysIn(period) > CANTEEN_LIMITS.planDaysMax) {
    return `A plan runs for at most ${CANTEEN_LIMITS.planDaysMax} days.`;
  }
  if (sameSlot.some((other) => periodsOverlap(period, other))) {
    return "They already have a plan for that meal on some of those days.";
  }
  return null;
}

export type EnrolmentState = "upcoming" | "running" | "ended" | "cancelled";

export function enrolmentState(
  enrolment: Period & { status: "active" | "cancelled" },
  today: string,
): EnrolmentState {
  if (enrolment.status === "cancelled") return "cancelled";
  if (today < enrolment.fromDay) return "upcoming";
  return today > enrolment.toDay ? "ended" : "running";
}
