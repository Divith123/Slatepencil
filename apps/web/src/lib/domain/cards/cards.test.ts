import { describe, expect, it } from "vitest";

import {
  DENIAL_REASONS,
  GRANTED_MESSAGE,
  addMonths,
  cardLabel,
  cardState,
  decideAccess,
  denialMessage,
  givenTo,
  lastDayOfCard,
  payloadText,
  readPayload,
  validityProblem,
  zoneDefaultLabel,
  REVOKE_REASONS,
  type CardFacts,
} from "./index.js";
import type { TimeWindow } from "../calendar/window.js";

// 2026-11-02 is a Monday, 2026-11-07 a Saturday.
const MON = "2026-11-02";
const SAT = "2026-11-07";

const card = (over: Partial<CardFacts> = {}): CardFacts => ({
  status: "active",
  revokedReason: null,
  validFrom: "2026-04-01",
  validUntil: "2027-03-31",
  holderActive: true,
  ...over,
});

const window = (over: Partial<TimeWindow> = {}): TimeWindow => ({
  validFrom: null,
  validUntil: null,
  weekdays: null,
  fromTime: null,
  untilTime: null,
  ...over,
});

const at = (day = MON, time = "10:00") => ({ day, time });

describe("whether a card opens a door", () => {
  it("opens it for a good card that has been given the zone", () => {
    expect(decideAccess(card(), true, window(), at())).toEqual({ granted: true });
  });

  it("does not open it for a code that names no card", () => {
    expect(decideAccess(null, true, window(), at())).toEqual({ granted: false, reason: "unknown" });
  });

  it("never opens it for a withdrawn card, whatever else is in order", () => {
    for (const reason of REVOKE_REASONS) {
      expect(
        decideAccess(card({ status: "revoked", revokedReason: reason }), true, window(), at()),
      ).toEqual({ granted: false, reason: "revoked" });
    }
  });

  it("looks at a withdrawn card before anything else about it", () => {
    const worst = card({
      status: "revoked",
      holderActive: false,
      validFrom: "2030-01-01",
      validUntil: "2030-12-31",
    });
    expect(decideAccess(worst, false, null, at())).toEqual({ granted: false, reason: "revoked" });
  });

  it("does not open it for someone who is no longer here", () => {
    expect(decideAccess(card({ holderActive: false }), true, window(), at())).toEqual({
      granted: false,
      reason: "holder_gone",
    });
  });

  it("is good from its first day to its last, both included", () => {
    expect(decideAccess(card(), true, window(), at("2026-03-31")).granted).toBe(false);
    expect(decideAccess(card(), true, window(), at("2026-04-01")).granted).toBe(true);
    expect(decideAccess(card(), true, window(), at("2027-03-31")).granted).toBe(true);
    expect(decideAccess(card(), true, window(), at("2027-04-01"))).toEqual({
      granted: false,
      reason: "expired",
    });
    expect(decideAccess(card(), true, window(), at("2026-03-31"))).toEqual({
      granted: false,
      reason: "not_yet_valid",
    });
  });

  it("does not open a door that is closed to cards, or that is not there", () => {
    expect(decideAccess(card(), false, window(), at())).toEqual({
      granted: false,
      reason: "zone_closed",
    });
    expect(decideAccess(card(), null, window(), at())).toEqual({
      granted: false,
      reason: "zone_closed",
    });
  });

  it("does not open a door the card was not given", () => {
    expect(decideAccess(card(), true, null, at())).toEqual({ granted: false, reason: "no_access" });
  });

  it("keeps to the days and hours the zone was given for", () => {
    const weekdays = window({ weekdays: 0b0111110, fromTime: "08:00", untilTime: "17:00" });
    expect(decideAccess(card(), true, weekdays, at(MON, "08:00")).granted).toBe(true);
    expect(decideAccess(card(), true, weekdays, at(MON, "07:59"))).toEqual({
      granted: false,
      reason: "outside_hours",
    });
    expect(decideAccess(card(), true, weekdays, at(MON, "17:00")).granted).toBe(false);
    expect(decideAccess(card(), true, weekdays, at(SAT, "10:00")).granted).toBe(false);
  });

  it("looks at the card before the door, and the door before the hours", () => {
    expect(decideAccess(card({ validUntil: "2026-10-01" }), false, null, at()).granted).toBe(false);
    expect(
      (decideAccess(card({ validUntil: "2026-10-01" }), false, null, at()) as { reason: string })
        .reason,
    ).toBe("expired");
    expect(
      (decideAccess(card(), false, window({ fromTime: "23:00" }), at()) as { reason: string })
        .reason,
    ).toBe("zone_closed");
  });

  it("has words for every reason, and the right ones for a withdrawn card", () => {
    for (const reason of DENIAL_REASONS) {
      expect(denialMessage(reason, null).length).toBeGreaterThan(10);
    }
    expect(denialMessage("revoked", "lost")).toBe("This card was reported lost.");
    expect(denialMessage("revoked", "stolen")).toBe("This card was reported stolen.");
    expect(denialMessage("revoked", "replaced")).toBe("A newer card has replaced this one.");
    expect(denialMessage("revoked", null)).toBe("This card was withdrawn.");
    expect(GRANTED_MESSAGE).toBe("Welcome.");
  });
});

describe("the code on a card", () => {
  const id = "0d6f8d3e-12ab-4c5d-8e9f-001122334455";
  const signature = "AbCdEfGhIjKlMnOpQrStUv";

  it("is written and read back", () => {
    const text = payloadText({ cardId: id, signature });
    expect(text).toBe(`SP1.${id}.${signature}`);
    expect(readPayload(text)).toEqual({ cardId: id, signature });
    expect(readPayload(`  ${text}\n`)).toEqual({ cardId: id, signature });
  });

  it("is refused unread when it is not exactly one of ours", () => {
    for (const text of [
      "",
      "hello",
      `SP2.${id}.${signature}`,
      `sp1.${id}.${signature}`,
      `SP1.${id.toUpperCase()}.${signature}`,
      `SP1.${id}.${signature.slice(1)}`,
      `SP1.${id}.${signature}x`,
      `SP1.${id.slice(1)}.${signature}`,
      `SP1.${id}.${signature}.more`,
      `SP1.${id}.${"a".repeat(200)}`,
    ]) {
      expect(readPayload(text)).toBeNull();
    }
  });
});

describe("how long a card is good for", () => {
  it("adds months to a day, held to the last day of a shorter month", () => {
    expect(addMonths("2026-11-02", 1)).toBe("2026-12-02");
    expect(addMonths("2026-01-31", 1)).toBe("2026-02-28");
    expect(addMonths("2028-01-31", 1)).toBe("2028-02-29");
    expect(addMonths("2026-12-15", 1)).toBe("2027-01-15");
    expect(addMonths("2026-11-02", 12)).toBe("2027-11-02");
    expect(addMonths("2026-03-31", 6)).toBe("2026-09-30");
  });

  it("ends a card on the day before the same date, so a year is a year and no more", () => {
    expect(lastDayOfCard("2026-04-01", 12)).toBe("2027-03-31");
    expect(lastDayOfCard("2026-11-05", 1)).toBe("2026-12-04");
    expect(lastDayOfCard("2026-01-01", 1)).toBe("2026-01-31");
    expect(lastDayOfCard("2028-02-29", 12)).toBe("2029-02-27");
  });

  it("refuses dates and lengths that make no card", () => {
    expect(validityProblem("2026-11-02", 12)).toBeNull();
    expect(validityProblem("2026-11-02", 60)).toBeNull();
    expect(validityProblem("2026-11-02", 0)).not.toBeNull();
    expect(validityProblem("2026-11-02", 61)).not.toBeNull();
    expect(validityProblem("2026-11-02", 1.5)).not.toBeNull();
    expect(validityProblem("nope", 12)).not.toBeNull();
  });

  it("says where a card stands on a day", () => {
    const good = { status: "active" as const, validFrom: "2026-04-01", validUntil: "2027-03-31" };
    expect(cardState(good, "2026-03-31")).toBe("upcoming");
    expect(cardState(good, "2026-04-01")).toBe("active");
    expect(cardState(good, "2027-03-31")).toBe("active");
    expect(cardState(good, "2027-04-01")).toBe("expired");
    expect(cardState({ ...good, status: "revoked" }, "2026-06-01")).toBe("revoked");
  });

  it("numbers a card for the eye", () => {
    expect(cardLabel(42)).toBe("ID-000042");
    expect(cardLabel(1234567)).toBe("ID-1234567");
  });

  it("says whose cards a zone is given to, in the institution's word", () => {
    expect(zoneDefaultLabel("none", "student")).toBe("Nobody; given one by one");
    expect(zoneDefaultLabel("students", "pupil")).toBe("Every pupil's card");
    expect(zoneDefaultLabel("staff", "student")).toBe("Every staff card");
    expect(zoneDefaultLabel("everyone", "student")).toBe("Every card");
  });

  it("gives a zone to the holders it is meant for", () => {
    expect(givenTo("none", "student")).toBe(false);
    expect(givenTo("students", "student")).toBe(true);
    expect(givenTo("students", "staff")).toBe(false);
    expect(givenTo("staff", "staff")).toBe(true);
    expect(givenTo("staff", "student")).toBe(false);
    expect(givenTo("everyone", "student")).toBe(true);
    expect(givenTo("everyone", "staff")).toBe(true);
  });
});
