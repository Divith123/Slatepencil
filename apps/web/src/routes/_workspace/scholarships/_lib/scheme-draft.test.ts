import { describe, expect, it } from "vitest";
import { schemeProblems, type SchemeDto } from "@/lib/domain/scholarships";

import { basisPointsOf, blankDraft, draftOf, sameDraft, toInput } from "./scheme-draft";

const scheme: SchemeDto = {
  id: "s1",
  name: "Merit award",
  description: "",
  funder: "The trust",
  eligibility: "Top ten",
  kind: "percent",
  value: 1250,
  chargeNames: ["tuition", "bus fee"],
  validFrom: "2026-04-01",
  validTo: "2027-03-31",
  budget: 5_000_000,
  seats: 4,
  status: "open",
  pending: 0,
  approved: 0,
  awarded: 0,
  budgetLeft: 5_000_000,
  createdByName: "Asha",
  updatedAt: "2026-04-01T00:00:00.000Z",
};

describe("the share a person types", () => {
  it("becomes hundredths of a percent", () => {
    expect(basisPointsOf("50")).toBe(5000);
    expect(basisPointsOf("12.5")).toBe(1250);
    expect(basisPointsOf("12,5")).toBe(1250);
    expect(basisPointsOf(" 3.33 ")).toBe(333);
  });

  it("is not a number when it is not understood", () => {
    for (const text of ["", "abc", "12.345", "-5", "5%"]) expect(basisPointsOf(text)).toBeNaN();
  });
});

describe("a scheme being written", () => {
  it("round-trips through its draft, so opening and saving it changes nothing", () => {
    const input = toInput(draftOf(scheme, "INR"), "INR");
    expect(input).toMatchObject({
      name: "Merit award",
      kind: "percent",
      value: 1250,
      chargeNames: ["tuition", "bus fee"],
      budget: 5_000_000,
      seats: 4,
      validFrom: "2026-04-01",
    });
    expect(schemeProblems(input)).toEqual([]);
  });

  it("reads a fixed sum as money in the institution's currency", () => {
    const draft = {
      ...draftOf(scheme, "INR"),
      kind: "fixed" as const,
      amount: "1,500.50",
      percent: "",
    };
    expect(toInput(draft, "INR").value).toBe(150_050);
  });

  it("leaves a budget or a number of seats empty for no limit", () => {
    const input = toInput({ ...draftOf(scheme, "INR"), budget: "", seats: "" }, "INR");
    expect(input).toMatchObject({ budget: null, seats: null });
  });

  it("says what is wrong with what was typed", () => {
    const blank = toInput(blankDraft(), "INR");
    expect(schemeProblems(blank)).toEqual(
      expect.arrayContaining(["Give the scheme a name.", "Choose the days it covers."]),
    );
    const typo = toInput(
      { ...draftOf(scheme, "INR"), percent: "fifty", seats: "two", budget: "lots" },
      "INR",
    );
    expect(schemeProblems(typo).length).toBeGreaterThanOrEqual(3);
  });

  it("keeps charge names as the server keeps them", () => {
    const input = toInput(
      { ...draftOf(scheme, "INR"), chargeNames: " Tuition, tuition ,, Bus  fee " },
      "INR",
    );
    expect(input.chargeNames).toEqual(["tuition", "bus fee"]);
  });

  it("knows when nothing changed", () => {
    const draft = draftOf(scheme, "INR");
    expect(sameDraft(draft, { ...draft })).toBe(true);
    expect(sameDraft(draft, { ...draft, funder: "A donor" })).toBe(false);
  });
});
