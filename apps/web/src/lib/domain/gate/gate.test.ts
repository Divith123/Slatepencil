import { describe, expect, it } from "vitest";

import {
  authorisedNow,
  barsNow,
  decideRelease,
  formatPass,
  nameKey,
  overstayed,
  passProblem,
  permissionProblems,
  readPass,
  samePerson,
  type PickupGrant,
  type ReleaseAsk,
} from "./index.js";

// 2026-11-02 is a Monday, 2026-11-07 a Saturday.
const MON = "2026-11-02";
const SAT = "2026-11-07";
const WEEKDAYS = 0b0111110;

const grant = (over: Partial<PickupGrant> = {}): PickupGrant => ({
  id: "g1",
  effect: "allow",
  personName: "Meena Rao",
  guardianId: "guardian-1",
  revoked: false,
  validFrom: null,
  validUntil: null,
  weekdays: null,
  fromTime: null,
  untilTime: null,
  ...over,
});

/** A day written as itself, for the sentences that take a day formatter. */
const asWritten = (value: string): string => value;

/** Why a pass in this state, for this day, cannot be used on Monday; null when it can. */
const problem = (status: "expected" | "used" | "cancelled", expectedOn: string): string | null =>
  passProblem({ status, expectedOn }, MON, asWritten);

const ask = (over: Partial<ReleaseAsk> = {}): ReleaseAsk => ({
  grants: [grant()],
  grantId: "g1",
  name: "",
  idChecked: true,
  registered: true,
  alreadyOut: false,
  holdOpen: false,
  now: { day: MON, time: "14:30" },
  ...over,
});

describe("who may collect a child now", () => {
  const now = { day: MON, time: "14:30" };

  it("lists the people whose permission holds now", () => {
    const grants = [
      grant({ id: "a", personName: "Meena Rao" }),
      grant({ id: "b", personName: "Ravi Rao", guardianId: "guardian-2", weekdays: 0b1000001 }),
    ];
    expect(authorisedNow(grants, now).map((one) => one.id)).toEqual(["a"]);
  });

  it("leaves out a permission that was withdrawn", () => {
    expect(authorisedNow([grant({ revoked: true })], now)).toEqual([]);
  });

  it("leaves out someone who is barred, whatever else they hold", () => {
    const grants = [
      grant({ id: "allow", personName: "Meena Rao", guardianId: "guardian-1" }),
      grant({ id: "bar", effect: "deny", personName: "Meena Rao", guardianId: "guardian-1" }),
    ];
    expect(authorisedNow(grants, now)).toEqual([]);
    expect(barsNow(grants, now).map((one) => one.id)).toEqual(["bar"]);
  });

  it("does not count a bar that is not in force yet, or has ended, or was withdrawn", () => {
    const allow = grant({ id: "allow" });
    const barred = (over: Partial<PickupGrant>) =>
      authorisedNow([allow, grant({ id: "bar", effect: "deny", ...over })], now).length;
    expect(barred({ validFrom: "2026-11-03" })).toBe(1);
    expect(barred({ validUntil: "2026-11-01" })).toBe(1);
    expect(barred({ revoked: true })).toBe(1);
    expect(barred({})).toBe(0);
  });

  it("bars a person by name too, when the bar was written without a guardian record", () => {
    const grants = [
      grant({ id: "allow", personName: "Meena  RAO", guardianId: "guardian-1" }),
      grant({ id: "bar", effect: "deny", personName: "meena rao", guardianId: null }),
    ];
    expect(authorisedNow(grants, now)).toEqual([]);
  });
});

describe("recognising the same person", () => {
  it("compares names without regard to case, spacing or punctuation", () => {
    expect(nameKey("  Meena   Rao. ")).toBe("meena rao");
    expect(
      samePerson({ name: "Meena Rao", guardianId: null }, { name: "meena  rao", guardianId: null }),
    ).toBe(true);
  });

  it("takes the same guardian record as the same person even under another spelling", () => {
    expect(
      samePerson({ name: "Meena Rao", guardianId: "g" }, { name: "M. Rao", guardianId: "g" }),
    ).toBe(true);
  });

  it("does not take two people for one because their names are close, or empty", () => {
    expect(
      samePerson({ name: "Meena Rao", guardianId: null }, { name: "Meena Rai", guardianId: null }),
    ).toBe(false);
    expect(samePerson({ name: "", guardianId: null }, { name: "", guardianId: null })).toBe(false);
    expect(samePerson({ name: "Meena", guardianId: "a" }, { name: "Other", guardianId: "b" })).toBe(
      false,
    );
  });
});

describe("releasing a child at the gate", () => {
  it("releases to a person who is authorised now, identity checked", () => {
    expect(decideRelease(ask())).toEqual({ outcome: "release", grantId: "g1", who: "Meena Rao" });
  });

  it("holds when the identity was not checked, even for an authorised person", () => {
    expect(decideRelease(ask({ idChecked: false }))).toMatchObject({
      outcome: "hold",
      reason: "id_not_checked",
    });
  });

  it("holds when nobody has authorised the person", () => {
    expect(decideRelease(ask({ grants: [], grantId: null, name: "Stranger" }))).toMatchObject({
      outcome: "hold",
      reason: "not_authorised",
      who: "Stranger",
    });
  });

  it("holds, never releases, to a person who is barred", () => {
    const grants = [grant(), grant({ id: "bar", effect: "deny" })];
    expect(decideRelease(ask({ grants }))).toMatchObject({ outcome: "hold", reason: "barred" });
  });

  it("holds a barred person before anything else is looked at", () => {
    const grants = [grant(), grant({ id: "bar", effect: "deny" })];
    const everythingElseWrong = ask({ grants, idChecked: false, alreadyOut: true, holdOpen: true });
    expect(decideRelease(everythingElseWrong)).toMatchObject({ reason: "barred" });
  });

  it("holds a barred person who is named by hand and not picked from the list", () => {
    const grants = [grant({ effect: "deny" })];
    expect(
      decideRelease(ask({ grants, grantId: null, name: "MEENA rao", idChecked: true })),
    ).toMatchObject({ outcome: "hold", reason: "barred" });
  });

  it("holds outside the hours or days of the permission", () => {
    const grants = [grant({ weekdays: WEEKDAYS, fromTime: "14:00", untilTime: "15:30" })];
    expect(decideRelease(ask({ grants, now: { day: SAT, time: "14:30" } }))).toMatchObject({
      reason: "outside_window",
    });
    expect(decideRelease(ask({ grants, now: { day: MON, time: "15:30" } }))).toMatchObject({
      reason: "outside_window",
    });
  });

  it("releases on whichever of a person's permissions holds now", () => {
    const grants = [
      grant({ id: "weekdays", weekdays: WEEKDAYS }),
      grant({ id: "one-saturday", validFrom: SAT, validUntil: SAT }),
    ];
    const onSaturday = decideRelease(
      ask({ grants, grantId: "weekdays", now: { day: SAT, time: "10:00" } }),
    );
    expect(onSaturday).toEqual({ outcome: "release", grantId: "one-saturday", who: "Meena Rao" });
  });

  it("holds a withdrawn permission, picked from a stale list", () => {
    expect(decideRelease(ask({ grants: [grant({ revoked: true })] }))).toMatchObject({
      outcome: "hold",
      reason: "not_authorised",
    });
  });

  it("holds when the permission picked is not there any more", () => {
    expect(decideRelease(ask({ grantId: "gone" }))).toMatchObject({ reason: "not_authorised" });
  });

  it("holds when the permission picked is a bar and not a permission", () => {
    const grants = [
      grant({ id: "g1", effect: "deny", personName: "Other Person", guardianId: "x" }),
    ];
    expect(decideRelease(ask({ grants, grantId: "g1" }))).toMatchObject({
      outcome: "hold",
      reason: "barred",
    });
  });

  it("does not let one person's permission release a child to another", () => {
    const grants = [
      grant({ id: "meena", personName: "Meena Rao", guardianId: "g-meena" }),
      grant({ id: "ravi", personName: "Ravi Rao", guardianId: "g-ravi", weekdays: 0b1000001 }),
    ];
    // The officer picks Ravi's permission, which does not hold on a Monday, while typing Meena's name.
    const decision = decideRelease(
      ask({ grants, grantId: "ravi", name: "Meena Rao", now: { day: MON, time: "14:30" } }),
    );
    expect(decision).toMatchObject({ outcome: "hold", reason: "outside_window", who: "Ravi Rao" });
  });

  it("holds a child who is no longer on the register", () => {
    expect(decideRelease(ask({ registered: false }))).toMatchObject({ reason: "not_registered" });
  });

  it("holds a second release for a child who has already gone", () => {
    expect(decideRelease(ask({ alreadyOut: true }))).toMatchObject({ reason: "already_out" });
  });

  it("holds while another release for the child is waiting for a supervisor", () => {
    expect(decideRelease(ask({ holdOpen: true }))).toMatchObject({ reason: "pending_hold" });
  });

  it("holds a person only named in a permission for another child's time", () => {
    const grants = [grant({ validFrom: "2026-12-01" })];
    expect(decideRelease(ask({ grants }))).toMatchObject({ reason: "outside_window" });
  });

  it("never releases without a permission that holds, however the ask is put", () => {
    const names = ["", "Meena Rao", "meena rao", "Someone Else", "   "];
    for (const name of names) {
      for (const grantId of [null, "g1", "missing"]) {
        for (const idChecked of [true, false]) {
          const decision = decideRelease({
            grants: [grant({ effect: "deny" })],
            grantId,
            name,
            idChecked,
            registered: true,
            alreadyOut: false,
            holdOpen: false,
            now: { day: MON, time: "14:30" },
          });
          expect(decision.outcome, `${JSON.stringify({ name, grantId, idChecked })}`).toBe("hold");
        }
      }
    }
  });
});

describe("what a permission needs before it is saved", () => {
  const window = {
    validFrom: null,
    validUntil: null,
    weekdays: null,
    fromTime: null,
    untilTime: null,
  };
  const problems = (over: Partial<Parameters<typeof permissionProblems>[0]> = {}) =>
    permissionProblems({ effect: "allow", personName: "Meena Rao", note: "", ...window, ...over });

  it("accepts a plain permission and a plain bar with a reason", () => {
    expect(problems()).toEqual([]);
    expect(problems({ effect: "deny", note: "Court order, 3 Nov" })).toEqual([]);
  });

  it("asks for a name", () => {
    expect(problems({ personName: "  " })).toEqual(["Give the name of the person."]);
  });

  it("asks why someone is barred", () => {
    expect(problems({ effect: "deny" })).toEqual([
      "Say why they are barred, so the next person to read it understands.",
    ]);
  });

  it("refuses an effect that is neither", () => {
    expect(problems({ effect: "maybe" })).toContain(
      "Say whether this person may collect them or is barred.",
    );
  });

  it("refuses days that are not real or run backwards", () => {
    expect(problems({ validFrom: "2026-02-30" })).toContain("Choose a real first day.");
    expect(problems({ validUntil: "soon" })).toContain("Choose a real last day.");
    expect(problems({ validFrom: "2026-11-05", validUntil: "2026-11-04" })).toContain(
      "The last day cannot be before the first day.",
    );
    expect(problems({ validFrom: "2026-11-05", validUntil: "2026-11-05" })).toEqual([]);
  });

  it("refuses a week with no day in it, or a mask past Saturday", () => {
    expect(problems({ weekdays: 0 })).toContain("Choose at least one day of the week.");
    expect(problems({ weekdays: 128 })).toContain("Choose at least one day of the week.");
    expect(problems({ weekdays: 1 })).toEqual([]);
  });

  it("refuses times that are not times or run backwards", () => {
    expect(problems({ fromTime: "25:00" })).toContain("Use a time like 14:00.");
    expect(problems({ untilTime: "3pm" })).toContain("Use a time like 15:30.");
    expect(problems({ fromTime: "15:00", untilTime: "15:00" })).toContain(
      "The end time must be after the start time.",
    );
    expect(problems({ fromTime: "14:00", untilTime: "15:00" })).toEqual([]);
  });
});

describe("a visitor's pass", () => {
  it("reads a pass however it was typed, and takes look-alike letters for the digits", () => {
    expect(readPass("7kq2-m9xd-4t5v")).toBe("7KQ2M9XD4T5V");
    expect(readPass(" 7KQ2 M9XD 4T5V ")).toBe("7KQ2M9XD4T5V");
    expect(readPass("OILOILOILOIL")).toBe("011011011011");
  });

  it("refuses text that cannot be a pass", () => {
    expect(readPass("")).toBeNull();
    expect(readPass("7KQ2M9XD4T5")).toBeNull();
    expect(readPass("7KQ2M9XD4T5VX")).toBeNull();
    expect(readPass("7KQ2M9XD4T5U")).toBeNull();
    expect(readPass("7KQ2-M9XD-4T5!")).toBeNull();
  });

  it("shows a pass in groups of four", () => {
    expect(formatPass("7KQ2M9XD4T5V")).toBe("7KQ2-M9XD-4T5V");
  });

  it("is good for the day it was issued for, once", () => {
    expect(problem("expected", MON)).toBeNull();
    expect(problem("used", MON)).toBe("That pass has already been used.");
    expect(problem("cancelled", MON)).toBe("That visit was called off.");
  });

  it("is refused before its day and after it", () => {
    expect(problem("expected", SAT)).toBe(`That pass is for ${SAT}, not today.`);
    expect(problem("expected", "2026-11-01")).toBe("That pass was for 2026-11-01 and has run out.");
  });

  it("says a used pass is used before anything about its day", () => {
    expect(problem("used", SAT)).toBe("That pass has already been used.");
  });

  it("notices a visitor still inside from an earlier day", () => {
    expect(overstayed("2026-11-01", MON)).toBe(true);
    expect(overstayed(MON, MON)).toBe(false);
  });
});
