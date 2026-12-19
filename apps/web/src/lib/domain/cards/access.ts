/**
 * Whether a card opens a door, decided in one place for the scanner and for the tests. A card
 * that has been withdrawn opens nothing, whatever is printed on it and however many times its code
 * has been seen before: the answer is worked out afresh on every scan from the card as it is now.
 */

import type { Moment, TimeWindow } from "../calendar/window.js";
import { coversMoment } from "../calendar/window.js";
import type { RevokeReason } from "./credential.js";

/** Why a card did not open a door, in the order they are looked at. */
export const DENIAL_REASONS = [
  "unknown",
  "revoked",
  "holder_gone",
  "not_yet_valid",
  "expired",
  "zone_closed",
  "no_access",
  "outside_hours",
] as const;
export type DenialReason = (typeof DENIAL_REASONS)[number];

export const DENIAL_LABELS: Record<DenialReason, string> = {
  unknown: "Not a card of ours",
  revoked: "Card withdrawn",
  holder_gone: "No longer here",
  not_yet_valid: "Not valid yet",
  expired: "Expired",
  zone_closed: "Door closed to cards",
  no_access: "No access here",
  outside_hours: "Outside the allowed hours",
};

/** What the card is, as it is now. */
export interface CardFacts {
  status: "active" | "revoked";
  revokedReason: RevokeReason | null;
  validFrom: string;
  validUntil: string;
  /** Whether the person it belongs to is still at the institution. */
  holderActive: boolean;
}

export type AccessVerdict = { granted: true } | { granted: false; reason: DenialReason };

/**
 * `card` is empty when the code is not one of ours or names no card. `zoneOpen` is empty when the
 * zone is not there, and false when it has been closed to cards. `window` is empty when the card
 * has not been given this zone; an empty limit within it does not limit.
 */
export function decideAccess(
  card: CardFacts | null,
  zoneOpen: boolean | null,
  window: TimeWindow | null,
  now: Moment,
): AccessVerdict {
  if (card === null) return { granted: false, reason: "unknown" };
  if (card.status === "revoked") return { granted: false, reason: "revoked" };
  if (!card.holderActive) return { granted: false, reason: "holder_gone" };
  if (now.day < card.validFrom) return { granted: false, reason: "not_yet_valid" };
  if (now.day > card.validUntil) return { granted: false, reason: "expired" };
  if (zoneOpen !== true) return { granted: false, reason: "zone_closed" };
  if (window === null) return { granted: false, reason: "no_access" };
  if (!coversMoment(window, now)) return { granted: false, reason: "outside_hours" };
  return { granted: true };
}

const REVOKED_WORDS: Record<RevokeReason, string> = {
  lost: "This card was reported lost.",
  stolen: "This card was reported stolen.",
  damaged: "This card was withdrawn after it was damaged.",
  left: "This card was withdrawn when they left.",
  replaced: "A newer card has replaced this one.",
  other: "This card was withdrawn.",
};

/** What to tell the person at the door, in a sentence. */
export function denialMessage(reason: DenialReason, revoked: RevokeReason | null): string {
  switch (reason) {
    case "unknown":
      return "This is not one of our cards.";
    case "revoked":
      return REVOKED_WORDS[revoked ?? "other"];
    case "holder_gone":
      return "They are no longer here, so the card opens nothing.";
    case "not_yet_valid":
      return "This card is not valid yet.";
    case "expired":
      return "This card has expired.";
    case "zone_closed":
      return "This door is closed to cards.";
    case "no_access":
      return "This card does not open this door.";
    case "outside_hours":
      return "This card does not open this door at this time.";
  }
}

export const GRANTED_MESSAGE = "Welcome.";
