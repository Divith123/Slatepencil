import { ALL_WEEKDAYS, weekdaysLabel } from "@/lib/domain/calendar";
import {
  ALLERGEN_LABELS,
  DIET_LABELS,
  type Allergen,
  type Diet,
  type OrderResultDto,
  type Problem,
} from "@/lib/domain/canteen";

type Say = (minor: number) => string;

/** What to tell the person at the counter when an order did not go through, with money in the institution's currency. */
export function resultSentence(result: OrderResultDto, money: Say): string {
  if (result.outcome === "blocked") return result.message;
  if (result.outcome === "declined" && result.reason === "short" && result.amount !== null) {
    return `The wallet is ${money(result.amount)} short for this order.`;
  }
  if (result.outcome === "declined" && result.reason === "limit" && result.amount !== null) {
    return result.amount === 0
      ? "The daily limit has been reached, so nothing more can be bought today."
      : `That is over the daily limit. ${money(result.amount)} is left for today.`;
  }
  return result.message;
}

/** One place where the books disagree, as a sentence. */
export function problemSentence(problem: Problem, money: Say): string {
  const said = money(problem.recorded);
  const other = problem.expected === null ? null : money(problem.expected);
  switch (problem.kind) {
    case "wallet_total":
      return `${problem.subject}: the wallet holds ${said} but its ledger adds up to ${other}.`;
    case "ledger_chain":
      return `${problem.subject}: the ledger says the balance became ${said}, but the lines before it make ${other}.`;
    case "order_without_charge":
      return `${problem.subject} cost ${said} but no charge was made for it.`;
    case "charge_mismatch":
      return `${problem.subject} cost ${said} but the charge on the ledger is ${other}.`;
    case "refund_mismatch":
      return other === null
        ? `${problem.subject} is marked refunded for ${said}, but no refund is on the ledger.`
        : `${problem.subject} cost ${said} but the refund on the ledger is ${other}.`;
    case "plan_mismatch":
      return other === null
        ? `The plan ${problem.subject} cost ${said} but no charge is on the ledger.`
        : `The plan ${problem.subject} cost ${said} but the ledger charged ${other}.`;
  }
}

export const allergenOptions = (Object.keys(ALLERGEN_LABELS) as Allergen[]).map((value) => ({
  value,
  label: ALLERGEN_LABELS[value],
}));

export const dietOptions = (Object.keys(DIET_LABELS) as Diet[]).map((value) => ({
  value,
  label: DIET_LABELS[value],
}));

/** The days something is on, for the middle of a sentence: "every day", "Mon to Fri". */
export const daysSentence = (mask: number | null): string =>
  mask === null || mask === ALL_WEEKDAYS ? "every day" : weekdaysLabel(mask);
