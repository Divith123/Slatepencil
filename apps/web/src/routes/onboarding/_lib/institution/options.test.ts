import { describe, expect, it } from "vitest";

import { defaultWorkingWeek } from "./options";

describe("defaultWorkingWeek", () => {
  it("is Monday to Friday where nothing says otherwise", () => {
    expect(defaultWorkingWeek("GB", "school", "k12")).toEqual(["mon", "tue", "wed", "thu", "fri"]);
    expect(defaultWorkingWeek("US", "university", "university")).toHaveLength(5);
    expect(defaultWorkingWeek("", null, "")).toEqual(["mon", "tue", "wed", "thu", "fri"]);
  });

  it("runs Sunday to Thursday in the countries that rest on Friday and Saturday", () => {
    expect(defaultWorkingWeek("SA", "school", "k12")).toEqual(["sun", "mon", "tue", "wed", "thu"]);
    expect(defaultWorkingWeek("eg", "college", "degree-college")).toEqual([
      "sun",
      "mon",
      "tue",
      "wed",
      "thu",
    ]);
  });

  it("runs Saturday to Wednesday in Iran", () => {
    expect(defaultWorkingWeek("IR", "school", "k12")).toEqual(["sat", "sun", "mon", "tue", "wed"]);
  });

  it("adds Saturday for the places in six-day countries that teach on it", () => {
    expect(defaultWorkingWeek("IN", "school", "k12")).toContain("sat");
    expect(defaultWorkingWeek("IN", "college", "degree-college")).toContain("sat");
    expect(defaultWorkingWeek("IN", "university", "university")).toContain("sat");
    expect(defaultWorkingWeek("IN", "training", "coaching")).toContain("sat");
  });

  it("leaves Saturday out for a pre-school, a skills institute or anything else", () => {
    expect(defaultWorkingWeek("IN", "school", "preschool")).not.toContain("sat");
    expect(defaultWorkingWeek("IN", "training", "skills")).not.toContain("sat");
    expect(defaultWorkingWeek("IN", "other", "other")).not.toContain("sat");
  });

  it("returns a fresh list each time", () => {
    const first = defaultWorkingWeek("GB", "school", "k12");
    first.push("sat");
    expect(defaultWorkingWeek("GB", "school", "k12")).toHaveLength(5);
  });
});
