import { describe, expect, it } from "vitest";

import {
  describeValue,
  normalizeChargeNames,
  schemeProblems,
  type SchemeInput,
} from "./scholarships.js";

const scheme = (over: Partial<SchemeInput> = {}): SchemeInput => ({
  name: "Merit award",
  description: "",
  funder: "The trust",
  eligibility: "Top of the class",
  kind: "percent",
  value: 5000,
  chargeNames: ["Tuition"],
  validFrom: "2026-04-01",
  validTo: "2027-03-31",
  budget: null,
  seats: null,
  ...over,
});

describe("what makes a scheme fit to save", () => {
  it("accepts a complete scheme", () => {
    expect(schemeProblems(scheme())).toEqual([]);
  });

  it("asks for a name", () => {
    expect(schemeProblems(scheme({ name: "  " }))).toContain("Give the scheme a name.");
  });

  it("keeps a percentage within the whole charge", () => {
    expect(schemeProblems(scheme({ value: 10_000 }))).toEqual([]);
    expect(schemeProblems(scheme({ value: 10_001 }))).toContain(
      "A scholarship cannot take off more than the whole charge.",
    );
    expect(schemeProblems(scheme({ value: 0 }))).toContain("Enter the share it takes off.");
    expect(schemeProblems(scheme({ kind: "fixed", value: 0 }))).toContain(
      "Enter the amount it gives.",
    );
    expect(schemeProblems(scheme({ kind: "fixed", value: 5_000_000 }))).toEqual([]);
  });

  it("wants whole numbers for the value, the budget and the seats", () => {
    expect(schemeProblems(scheme({ value: 12.5 }))).not.toEqual([]);
    expect(schemeProblems(scheme({ budget: 0 }))).not.toEqual([]);
    expect(schemeProblems(scheme({ budget: 1.5 }))).not.toEqual([]);
    expect(schemeProblems(scheme({ seats: 0 }))).not.toEqual([]);
    expect(schemeProblems(scheme({ budget: 100_000, seats: 3 }))).toEqual([]);
  });

  it("wants the days it covers in order", () => {
    expect(schemeProblems(scheme({ validFrom: "2027-04-01" }))).toContain(
      "It cannot end before it starts.",
    );
    expect(schemeProblems(scheme({ validFrom: "" }))).toContain("Choose the days it covers.");
    expect(schemeProblems(scheme({ validFrom: "2026-04-01", validTo: "2026-04-01" }))).toEqual([]);
  });

  it("limits how many kinds of charge it names", () => {
    const many = Array.from({ length: 11 }, (_, n) => `charge ${n}`);
    expect(schemeProblems(scheme({ chargeNames: many }))).toContain(
      "Name at most 10 kinds of charge.",
    );
  });
});

describe("charge names", () => {
  it("are kept trimmed, lower case and once each", () => {
    expect(normalizeChargeNames(["  Tuition ", "tuition", "Bus  fee", ""])).toEqual([
      "tuition",
      "bus fee",
    ]);
  });
});

describe("saying what a scheme gives", () => {
  it("writes a share and a sum", () => {
    expect(describeValue("percent", 5000, "INR")).toBe("50% off");
    expect(describeValue("percent", 1250, "INR")).toBe("12.5% off");
    expect(describeValue("percent", 333, "INR")).toBe("3.33% off");
    expect(describeValue("fixed", 1_000_000, "INR")).toContain("in all");
  });
});
