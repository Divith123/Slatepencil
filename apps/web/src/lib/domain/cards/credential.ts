/**
 * What an ID card is: who holds it, how long it is good for, and why one is withdrawn. A card is a
 * credential of its own, apart from the holder's login and role: what a card opens is decided by
 * the zones given to it, and a login never opens a door.
 */

import { isDay } from "../calendar/calendar.js";

export const CARD_LIMITS = {
  nameMax: 80,
  footerMax: 120,
  noteMax: 200,
  /** The most months a card can be issued for. */
  maxMonths: 60,
  /** The most zones one card can open. */
  zonesMax: 40,
  /** The fewest letters a search for a holder may start from, so the register cannot be browsed. */
  lookupMin: 2,
  lookupMax: 8,
  pageMax: 100,
  /** The longest a scanned code can be before it is refused unread. */
  payloadMax: 120,
} as const;

/** Whose a card is. Students and staff carry cards; a visitor has a pass at the gate instead. */
export type HolderKind = "student" | "staff";

/** Why a card was withdrawn. Every one but `other` says enough on its own. */
export const REVOKE_REASONS = ["lost", "stolen", "damaged", "left", "replaced", "other"] as const;
export type RevokeReason = (typeof REVOKE_REASONS)[number];

export const REVOKE_LABELS: Record<RevokeReason, string> = {
  lost: "Lost",
  stolen: "Stolen",
  damaged: "Damaged",
  left: "No longer here",
  replaced: "Replaced by a newer card",
  other: "Another reason",
};

/** The colours a card template may take, so a student's card and a staff card tell apart at a glance. */
export const CARD_ACCENTS = ["sky", "green", "amber", "orange", "pink", "purple", "gray"] as const;
export type CardAccent = (typeof CARD_ACCENTS)[number];

/** The number printed on a card: `ID-000042`. */
export const cardLabel = (number: number): string => `ID-${String(number).padStart(6, "0")}`;

const pad = (value: number, width = 2): string => String(value).padStart(width, "0");

/** The day a number of months after another, held to the last day of a shorter month: 31 Jan + 1 is 28 Feb. */
export function addMonths(day: string, months: number): string {
  const [year = 0, month = 1, date = 1] = day.split("-").map(Number);
  const index = year * 12 + (month - 1) + months;
  const targetYear = Math.floor(index / 12);
  const targetMonth = index % 12;
  const lastDay = new Date(Date.UTC(targetYear, targetMonth + 1, 0)).getUTCDate();
  return `${pad(targetYear, 4)}-${pad(targetMonth + 1)}-${pad(Math.min(date, lastDay))}`;
}

/** The last day a card issued from a day for a number of months is good: one month from the 5th ends on the 4th. */
export function lastDayOfCard(from: string, months: number): string {
  const next = Date.parse(`${addMonths(from, months)}T00:00:00Z`) - 86_400_000;
  return new Date(next).toISOString().slice(0, 10);
}

/** Why a card cannot be issued for these dates, or null. */
export function validityProblem(from: string, months: number): string | null {
  if (!isDay(from)) return "Choose the first day of the card.";
  if (!Number.isInteger(months) || months < 1 || months > CARD_LIMITS.maxMonths) {
    return `A card is good for between 1 and ${CARD_LIMITS.maxMonths} months.`;
  }
  return null;
}

/** Where a card stands on a day, for a list: still to start, good, past its last day, or withdrawn. */
export type CardState = "upcoming" | "active" | "expired" | "revoked";

export function cardState(
  card: { status: "active" | "revoked"; validFrom: string; validUntil: string },
  today: string,
): CardState {
  if (card.status === "revoked") return "revoked";
  if (today < card.validFrom) return "upcoming";
  return today > card.validUntil ? "expired" : "active";
}
