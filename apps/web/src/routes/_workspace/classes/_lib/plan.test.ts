import { describe, expect, it } from "vitest";
import { termsFor } from "@/lib/institution";

import { defaultChoices, planClasses, splitList, suggestName } from "./plan";
import { stagesOf } from "./stages";

const stages = (countryCode: string, kind?: string) =>
  stagesOf(termsFor({ type: "school", kind, countryCode }));

describe("planClasses", () => {
  it("proposes the core years of the institution's country", () => {
    const india = stages("IN");
    const plan = planClasses(defaultChoices(india), india);
    expect(plan[0]).toEqual({ name: "Class 1", stage: "primary" });
    expect(plan.at(-1)).toEqual({ name: "Class 10", stage: "secondary" });
    const england = stages("GB");
    expect(planClasses(defaultChoices(england), england).map((one) => one.name)).toEqual([
      "Year 1",
      "Year 2",
      "Year 3",
      "Year 4",
      "Year 5",
      "Year 6",
      "Year 7",
      "Year 8",
      "Year 9",
      "Year 10",
      "Year 11",
    ]);
    const nigeria = stages("NG");
    expect(planClasses(defaultChoices(nigeria), nigeria).map((one) => one.name)).toContain("JSS 1");
  });

  it("proposes only what a kind of school runs, early years and all", () => {
    const nursery = stages("IN", "preschool");
    expect(planClasses(defaultChoices(nursery), nursery).map((one) => one.name)).toEqual([
      "Nursery",
      "LKG",
      "UKG",
    ]);
  });

  it("drops repeated names and stages that are off", () => {
    const india = stages("IN");
    const choices = defaultChoices(india);
    choices["pre-primary"] = { enabled: true, names: "Nursery, nursery, ,LKG" };
    expect(planClasses(choices, india).filter((item) => item.stage === "pre-primary")).toHaveLength(
      2,
    );
    choices.primary = { enabled: false, names: "Class 1" };
    expect(planClasses(choices, india).some((item) => item.stage === "primary")).toBe(false);
  });
});

describe("splitList and suggestName", () => {
  it("splits on commas, semicolons and new lines", () => {
    expect(splitList("A, B;C\nD")).toEqual(["A", "B", "C", "D"]);
  });

  it("suggests the next number, or a plain name in the institution's word", () => {
    expect(suggestName(["Class 11", "Class 12"])).toBe("Class 13");
    expect(suggestName(["Nursery"])).toBe("New class");
    expect(suggestName([], "programme")).toBe("New programme");
    expect(suggestName(["New class"])).toBe("New class 2");
    expect(suggestName(["Class 1", "Class 2", "Class 3"])).toBe("Class 4");
  });
});
