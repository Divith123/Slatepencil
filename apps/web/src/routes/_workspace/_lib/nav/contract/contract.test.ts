import { describe, expect, it } from "vitest";

import { KINDS } from "@/lib/institution";

import { NAV_AREAS } from "../areas";
import { stateOf } from "../types";
import { TYPES, rows } from "../test-helpers";
import { landingHref, type NavWho } from "../visibility/visible-sections";
import { termsFor } from "@/lib/institution/terms";

const entries = NAV_AREAS.flatMap((area) => area.sections.flatMap((section) => section.entries));

/** The 19 kind ids the specification lists (section 6), by type. */
const SPEC_KINDS: Record<string, string[]> = {
  school: ["k12", "primary", "secondary", "preschool", "special", "religious"],
  college: ["degree-college", "junior-college", "community-college", "polytechnic"],
  university: ["university", "affiliating-university", "open-university"],
  training: ["coaching", "skills", "language", "arts-academy", "sports-academy"],
  other: ["other"],
};

const person = (can: (permission: string) => boolean): NavWho => ({
  terms: termsFor({ type: "school", kind: "k12", countryCode: "IN" }),
  kind: "k12",
  can,
  owner: false,
});

const ids = (rowsOf: ReturnType<typeof rows>) => new Set(rowsOf.map((row) => row.id));

// Check B (every roadmap module placed, vendor tools kept out) is in areas.test.ts, "roadmap coverage".
describe("the navigation checks of the specification (section 12.5)", () => {
  it("A: every row has an id, an icon, a label for every type and a known module", () => {
    for (const entry of entries) {
      expect(entry.id).not.toBe("");
      expect(entry.icon).toBeDefined();
      for (const number of entry.modules ?? []) {
        expect(number).toBeGreaterThanOrEqual(1);
        expect(number).toBeLessThanOrEqual(53);
      }
    }
    for (const type of TYPES)
      for (const row of [...rows(type, "", "daily"), ...rows(type, "", "roadmap")])
        expect(row.label.trim()).not.toBe("");
  });

  it("A: the kinds are the nineteen the specification names", () => {
    for (const type of TYPES) expect(KINDS[type].map((kind) => kind.id)).toEqual(SPEC_KINDS[type]);
  });

  it("F: a narrower role or a smaller institution only ever shrinks the menu", () => {
    for (const type of TYPES) {
      const full = ids(rows(type, "", "daily", ["library", "transport"], () => true, true));
      const fewerGrants = ids(
        rows(type, "", "daily", ["library", "transport"], () => false, false),
      );
      const fewerCapabilities = ids(rows(type, "", "daily", [], () => true, true));
      expect([...fewerGrants].every((id) => full.has(id))).toBe(true);
      expect([...fewerCapabilities].every((id) => full.has(id))).toBe(true);
      expect(fewerGrants.size).toBeLessThan(full.size);
    }
  });

  it("G: an unknown kind of institution never falls back to every module", () => {
    const every = rows("other", "other", "daily", ["payroll", "library"]).length;
    expect(rows("other", "no-such-kind", "daily").length).toBeLessThanOrEqual(every);
    expect(rows("other", "no-such-kind", "roadmap").filter((row) => !row.optional).length).toBe(
      rows("other", "other", "roadmap").filter((row) => !row.optional).length,
    );
  });

  it("25: after a permission is revoked, an area lands on the last page still allowed, else its first", () => {
    const people = NAV_AREAS.find((area) => area.id === "people")!;
    const everything = person(() => true);
    expect(landingHref(people, everything, "/staff")).toBe("/staff");
    // Staff access is revoked: the page left open there is no longer one to return to.
    const withoutStaff = person((permission) => permission !== "staff.view");
    expect(landingHref(people, withoutStaff, "/staff")).toBe(landingHref(people, withoutStaff));
    expect(landingHref(people, withoutStaff, "/staff")).not.toBe("/staff");
    // A page opened under another page's address still counts as that page.
    expect(landingHref(people, everything, "/students/42")).toBe("/students/42");
    // Nothing at all to open: the person stays where they are.
    expect(
      landingHref(
        people,
        person(() => false),
        "/staff",
      ),
    ).toBe("/classes");
    const campus = NAV_AREAS.find((area) => area.id === "campus")!;
    expect(
      landingHref(
        campus,
        person(() => false),
        "/library",
      ),
    ).toBeUndefined();
  });

  it("26: an address stays routable and authorised after its row moved", () => {
    const reports = entries.find((entry) => entry.href === "/report-cards");
    expect(reports?.permission).toBe("exams.view");
    expect(entries.filter((entry) => entry.href === "/report-cards")).toHaveLength(1);
  });

  it("J: nothing is ready unless it has a page, and a page is always ready", () => {
    for (const entry of entries) {
      expect(stateOf(entry) === "ready").toBe(entry.href !== undefined);
    }
  });

  it.todo(
    "C: every contextual page names its persona, top job, owning service, permission, states, deep link and empty and error states (spec 11.1). The page list is spec 8; nothing models it yet",
  );
  it.todo(
    "D: every sensitive action (refund, grade publication, payroll, safeguarding access) has a maker and a checker and an audit event. Needs the API, not the sidebar",
  );
  it.todo(
    "E: no hidden page has an open API path, legacy URLs included. Needs a table-driven API test of role against route",
  );
  it.todo("H: the provider console has its own authorization and no tenant menu embeds it");
  it.todo(
    "I: the learner, guardian, applicant and alumni experiences are scoped to self or relationship",
  );
});

describe("the task journeys the specification asks to be tested (section 13.4)", () => {
  // Journey 21 is tested in areas.test.ts; 23 and 30 (search) in search-items.test.ts; 25 and 26 above.
  // The rest need a feature that does not exist yet, or the API; they are listed so none is forgotten.
  it.todo(
    "1 School teacher opens own classes from Home: finds an authorized class, not the whole-school directory",
  );
  it.todo("2 Teacher opens a colleague's class by URL: the server denies it");
  it.todo(
    "3 Admissions officer handles a duplicate enquiry: one linked person, no second application identity",
  );
  it.todo("4 Two applicants accept the final place: no overbooking");
  it.todo(
    "5 Student register edited after offline sync: a conflict to review, not a silent overwrite",
  );
  it.todo(
    "6 A result draft exists before publication: absent from the guardian portal, AI, exports and notifications",
  );
  it.todo("7 Exam controller publishes then corrects a mark: versioned correction history");
  it.todo("8 A payment callback repeats: one committed allocation and one receipt");
  it.todo("9 A payment arrives after the applicant withdrew: an explicit reconciliation workflow");
  it.todo("10 The person who raised a refund approves it: refused when policy forbids");
  it.todo("11 Custody rights are revoked: the guardian's session and links lose access");
  it.todo(
    "12 Campus A's IT administrator opens a confidential record of Campus B: denied and not indexed",
  );
  it.todo("13 A counselling case appears in a Home notification: its details are redacted");
  it.todo("14 A safety pickup pass is reused: rejected, event kept");
  it.todo(
    "15 A university course fills during registration: a waitlist or an error, not a phantom success",
  );
  it.todo("16 A prerequisite override expires: later registrations recheck the policy");
  it.todo(
    "17 A training learner moves between rolling cohorts: attendance and fees keep their history",
  );
  it.todo("18 A data import resumes after a timeout: idempotent, reconciled, nothing corrupted");
  it.todo(
    "19 An employee is offboarded with a tab open: the API and search deny at once or at a guarded refresh",
  );
  it.todo("20 A provider role opens a tenant URL: no implicit tenant grant");
  it.todo("22 No internet on a phone's attendance form: unsynced status shown, reconciled later");
  it.todo("24 An audit export is opened by an accountant who may not: denied");
  it.todo("27 A new institution of no set type: nothing everything-enabled");
  it.todo("28 A long GB school label at 200% zoom: untruncated accessible name, no overlap");
  it.todo(
    "29 AI tries to publish results by itself: needs the right human authorization and an explicit action",
  );
});
