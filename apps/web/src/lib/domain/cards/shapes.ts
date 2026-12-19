/** The shapes the cards' answers take on their way to the screens. */

import type { TimeWindow } from "../calendar/window.js";
import type { DenialReason } from "./access.js";
import type { CardAccent, CardState, HolderKind, RevokeReason } from "./credential.js";

/** Which holders a zone is given to automatically when a card is issued. */
export const ZONE_DEFAULTS = ["none", "students", "staff", "everyone"] as const;
export type ZoneDefault = (typeof ZONE_DEFAULTS)[number];

/** Whose cards a zone is given to, in words; `person` is what the institution calls one of its students, lower case. */
export const zoneDefaultLabel = (zone: ZoneDefault, person: string): string =>
  zone === "none"
    ? "Nobody; given one by one"
    : zone === "students"
      ? `Every ${person}'s card`
      : zone === "staff"
        ? "Every staff card"
        : "Every card";

/** Whether a zone is given to a kind of holder when their card is issued. */
export const givenTo = (zone: ZoneDefault, holder: HolderKind): boolean =>
  zone === "everyone" ||
  (zone === "students" && holder === "student") ||
  (zone === "staff" && holder === "staff");

export interface TemplateDto {
  id: string;
  name: string;
  holder: HolderKind;
  validMonths: number;
  footer: string;
  accent: CardAccent;
  retired: boolean;
}

export interface ZoneDto {
  id: string;
  name: string;
  defaultFor: ZoneDefault;
  /** False while the zone is closed to cards; every scan there is turned away. */
  open: boolean;
  retired: boolean;
}

/** A zone a card opens, and when. */
interface AccessDto extends TimeWindow {
  zoneId: string;
  zoneName: string;
}

export interface HolderDto {
  kind: HolderKind;
  id: string;
  name: string;
  number: string;
  group: string;
  /** The card they hold now, if any. */
  card: { id: string; number: number; label: string } | null;
}

export interface CredentialDto {
  id: string;
  number: number;
  label: string;
  holderKind: HolderKind;
  holderId: string | null;
  holderName: string;
  holderNumber: string;
  holderGroup: string;
  templateName: string;
  accent: CardAccent;
  state: CardState;
  validFrom: string;
  validUntil: string;
  issuedAt: string;
  issuedByName: string;
  revokedAt: string | null;
  revokedReason: RevokeReason | null;
  revokedNote: string;
  revokedByName: string;
  /** The card this one replaced, if it replaced one. */
  replacesLabel: string | null;
  access: AccessDto[];
}

/** What a card face is printed from. The code is the card's own signed QR. */
export interface PrintCardDto {
  id: string;
  label: string;
  holderKind: HolderKind;
  holderName: string;
  holderNumber: string;
  holderGroup: string;
  accent: CardAccent;
  footer: string;
  validUntil: string;
  institution: string;
  payload: string;
}

export interface ScanResultDto {
  granted: boolean;
  reason: DenialReason | null;
  message: string;
  zoneName: string;
  /** Who the card belongs to, so the person at the door can see it is theirs. Empty when unknown. */
  holder: { kind: HolderKind; name: string; number: string; group: string } | null;
  cardLabel: string | null;
}

export interface ScanDto {
  id: string;
  at: string;
  granted: boolean;
  reason: DenialReason | null;
  message: string;
  zoneName: string;
  cardLabel: string | null;
  holderName: string;
  actorName: string;
}

export interface ScansTodayDto {
  day: string;
  granted: number;
  denied: number;
  /** Turned away because the card had been withdrawn: the ones worth a second look. */
  withdrawn: number;
}

export interface CardEventDto {
  id: string;
  at: string;
  kind: CardEventKind;
  summary: string;
  actorName: string;
}

export const CARD_EVENT_KINDS = [
  "card.issued",
  "card.replaced",
  "card.revoked",
  "card.access",
  "card.printed",
  "template.saved",
  "template.retired",
  "zone.saved",
  "zone.retired",
] as const;
export type CardEventKind = (typeof CARD_EVENT_KINDS)[number];

export const CARD_EVENT_LABELS: Record<CardEventKind, string> = {
  "card.issued": "Card issued",
  "card.replaced": "Card replaced",
  "card.revoked": "Card withdrawn",
  "card.access": "Access changed",
  "card.printed": "Card printed",
  "template.saved": "Template saved",
  "template.retired": "Template retired",
  "zone.saved": "Zone saved",
  "zone.retired": "Zone retired",
};
