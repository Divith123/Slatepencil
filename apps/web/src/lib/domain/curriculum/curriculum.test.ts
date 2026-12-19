import { describe, expect, it } from "vitest";
import {
  percentOf,
  planProblems,
  progressOf,
  sumProgress,
  unitsOf,
  type SyllabusTopicDto,
} from "./curriculum.js";

const topic = (lineage: string, plannedBy: string | null, unit = "Numbers"): SyllabusTopicDto => ({
  id: `id-${lineage}`,
  lineage,
  unit,
  title: `Topic ${lineage}`,
  outcomes: "",
  plannedBy,
  lessons: 2,
});

describe("progress against the plan", () => {
  it("counts covered, due and behind against today", () => {
    const topics = [topic("a", "2026-07-01"), topic("b", "2026-08-01"), topic("c", "2026-12-01")];
    expect(progressOf(topics, new Set(["a"]), "2026-09-01")).toEqual({
      total: 3,
      covered: 1,
      due: 2,
      behind: 1,
    });
    expect(progressOf(topics, new Set(["c"]), "2026-09-01")).toMatchObject({
      covered: 1,
      behind: 2,
    });
  });

  it("is not behind on the planned day itself, nor for a topic with no day", () => {
    expect(
      progressOf([topic("a", "2026-09-01"), topic("b", null)], new Set(), "2026-09-01"),
    ).toEqual({
      total: 2,
      covered: 0,
      due: 0,
      behind: 0,
    });
  });

  it("ignores coverage of a topic the plan no longer has", () => {
    expect(progressOf([topic("a", null)], new Set(["gone"]), "2026-09-01").covered).toBe(0);
  });

  it("adds sections together and rounds a share down", () => {
    const one = { total: 4, covered: 1, due: 2, behind: 1 };
    expect(sumProgress([one, one])).toEqual({ total: 8, covered: 2, due: 4, behind: 2 });
    expect(sumProgress([])).toEqual({ total: 0, covered: 0, due: 0, behind: 0 });
    expect(percentOf(199, 200)).toBe(99);
    expect(percentOf(0, 0)).toBe(0);
  });
});

describe("a plan before it is saved", () => {
  const good = {
    title: "Numbers",
    topics: [{ title: "Fractions", outcomes: "", plannedBy: null, lessons: 3 }],
  };

  it("passes when every unit and topic is named and well formed", () => {
    expect(planProblems([good])).toEqual([]);
    expect(planProblems([])).toEqual([]);
  });

  it("names what is wrong and where", () => {
    expect(
      planProblems([
        { title: " ", topics: [{ title: "", outcomes: "", plannedBy: "1 May", lessons: 1.5 }] },
      ]),
    ).toEqual([
      "Unit 1 needs a title.",
      "Unit 1, topic 1 needs a title.",
      "Unit 1, topic 1: lessons is a whole number up to 200.",
      "Unit 1, topic 1: the planned day is written as YYYY-MM-DD.",
    ]);
    const twice = { ...good.topics[0]!, lineage: "x" };
    expect(planProblems([{ title: "A", topics: [twice, twice] }])).toEqual([
      "Unit 1, topic 2 repeats another topic.",
    ]);
  });

  it("groups saved topics back into their units, in order", () => {
    const units = unitsOf([topic("a", null), topic("b", null), topic("c", null, "Shapes")]);
    expect(units.map((unit) => [unit.title, unit.topics.map((one) => one.lineage)])).toEqual([
      ["Numbers", ["a", "b"]],
      ["Shapes", ["c"]],
    ]);
  });
});
