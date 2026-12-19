import { describe, expect, it } from "vitest";

import { KINDS, type InstitutionType } from "@/lib/institution";

import { availability, capabilitiesFor } from "./availability";
import { TYPES, labels, rows } from "../test-helpers";

const daily = (type: InstitutionType, kind: string) => labels(type, kind, "daily");
const where = (type: InstitutionType, kind: string, capabilities: string[]) => ({
  type,
  kind,
  capabilities,
});

const payroll = (rowsOf: ReturnType<typeof rows>) =>
  rowsOf.find((row) => row.label === "Payroll & leave");
const wellbeing = (capabilities: readonly string[]) =>
  rows("other", "other", "roadmap", capabilities).find((row) => row.label === "Wellbeing");

describe("what each kind of institution sees", () => {
  it("covers nineteen kinds across the five types", () => {
    const counts = TYPES.map((type) => KINDS[type].length);
    expect(counts).toEqual([6, 4, 3, 5, 1]);
    expect(counts.reduce((total, count) => total + count, 0)).toBe(19);
  });

  it("gives every kind labels that fit the panel, in the panel and on the Roadmap", () => {
    for (const type of TYPES)
      for (const kind of KINDS[type])
        for (const mode of ["daily", "roadmap"] as const)
          for (const label of labels(type, kind.id, mode)) {
            expect(label).not.toBe("");
            expect(label.length).toBeLessThanOrEqual(24);
          }
  });

  it("speaks the words of each kind", () => {
    expect(daily("school", "k12")).toEqual(expect.arrayContaining(["Classes", "Students"]));
    expect(daily("school", "preschool")).toContain("Children");
    expect(daily("college", "degree-college")).toContain("Programmes");
    expect(daily("college", "junior-college")).toContain("Classes");
    expect(daily("university", "university")).toContain("Grade reports");
    expect(daily("training", "coaching")).toEqual(expect.arrayContaining(["Students", "Tests"]));
    expect(daily("training", "skills")).toEqual(
      expect.arrayContaining(["Learners", "Assessments", "Sessions"]),
    );
    expect(daily("training", "language")).toContain("Course plans");
  });

  it("leaves out what a type does not have, and what it only has by choice", () => {
    expect(labels("school", "k12", "roadmap")).not.toContain("Research");
    expect(labels("college", "degree-college", "roadmap")).toContain("Research");
    expect(labels("training", "coaching", "daily")).not.toContain("Library");
    expect(labels("university", "university", "daily")).toContain("Library");
    // Optional rows are listed as optional, so they are not mistaken for planned ones.
    const optional = rows("training", "coaching", "roadmap").filter((row) => row.optional);
    expect(optional.map((row) => row.label)).toEqual(
      expect.arrayContaining(["Library", "Residence", "Meals", "Sports", "Alumni"]),
    );
  });

  it("starts an institution of no set type with the least, never with everything", () => {
    const optional = rows("other", "other", "roadmap")
      .filter((row) => row.optional)
      .map((row) => row.label);
    expect(optional).toEqual(
      expect.arrayContaining(["Payroll & leave", "Wellbeing", "Safeguarding", "Accounting"]),
    );
    expect(labels("other", "other", "roadmap")).not.toContain("Research");
    // An unknown kind implies no capability, so it falls back to nothing extra (spec 12.5 check G).
    expect(capabilitiesFor("no-such-kind")).toEqual([]);
    expect(labels("other", "no-such-kind", "daily")).toEqual(labels("other", "other", "daily"));
  });

  it("adds a module for an institution that declares its capability", () => {
    // Payroll & leave is built: optional for this type on the Roadmap, a page once declared.
    expect(payroll(rows("other", "other", "roadmap"))?.optional).toBe(true);
    expect(payroll(rows("other", "other", "daily"))).toBeUndefined();
    expect(payroll(rows("other", "other", "daily", ["payroll"]))?.href).toBe("/payroll");
    // Wellbeing is not built: once declared it is a planned module, no longer an optional one.
    expect(wellbeing([])?.optional).toBe(true);
    expect(wellbeing(["counselling"])?.optional).toBe(false);
    expect(labels("training", "sports-academy", "roadmap")).toContain("Sports");
    expect(
      rows("training", "sports-academy", "roadmap").find((r) => r.label === "Sports")?.optional,
    ).toBe(false);
  });

  it("leaves out the hostel and the buses of a university that teaches at a distance, unless chosen", () => {
    for (const kind of ["university", "affiliating-university"]) {
      expect(labels("university", kind, "daily")).toContain("Transport");
      expect(labels("university", kind, "daily")).toContain("Hostel");
    }
    expect(labels("university", "open-university", "daily")).not.toContain("Transport");
    expect(labels("university", "open-university", "daily")).not.toContain("Hostel");
    const hostel = rows("university", "open-university", "roadmap").find(
      (r) => r.label === "Hostel",
    );
    expect(hostel?.optional).toBe(true);
    expect(labels("university", "open-university", "daily", ["boarding"])).toContain("Hostel");
  });

  it("checks type, kind and capability one after another", () => {
    const entry = {
      types: ["school"] as const,
      optionalFor: ["training"] as const,
      capability: "sports" as const,
    };
    expect(availability(entry, where("school", "k12", []))).toBe("yes");
    expect(availability(entry, where("training", "coaching", []))).toBe("optional");
    expect(availability(entry, where("training", "coaching", ["sports"]))).toBe("yes");
    expect(availability(entry, where("university", "university", ["sports"]))).toBe("no");
  });
});
