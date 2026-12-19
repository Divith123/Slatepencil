import { describe, expect, it } from "vitest";

import {
  addRule,
  canAddRule,
  describeRule,
  paperSize,
  rulesFrom,
  ruleProblems,
  sameRules,
  toRules,
} from "./rule-state";

describe("the rules of a blueprint being written", () => {
  const saved = rulesFrom([
    { tag: "algebra", difficulty: "easy", count: 4 },
    { tag: null, difficulty: null, count: 2 },
  ]);

  it("give every row its own key, also after one is added", () => {
    expect(saved.map((rule) => rule.key)).toEqual(["rule-0", "rule-1"]);
    const more = addRule(saved);
    expect(more.map((rule) => rule.key)).toEqual(["rule-0", "rule-1", "rule-2"]);
    expect(addRule(more.filter((rule) => rule.key !== "rule-2")).at(-1)?.key).toBe("rule-2");
  });

  it("send the server only tag, level and count", () => {
    expect(toRules(saved)[0]).toEqual({ tag: "algebra", difficulty: "easy", count: 4 });
  });

  it("know when a save would change nothing", () => {
    expect(sameRules(saved, rulesFrom(toRules(saved)))).toBe(true);
    expect(sameRules(saved, saved.toReversed())).toBe(false);
    expect(sameRules(saved, saved.slice(0, 1))).toBe(false);
    expect(
      sameRules(
        saved,
        saved.map((rule) => ({ ...rule, count: rule.count + 1 })),
      ),
    ).toBe(false);
  });

  it("add up to the size of the paper", () => {
    expect(paperSize(saved)).toBe(6);
    expect(paperSize([])).toBe(0);
  });

  it("need at least one rule before the blueprint can be approved, and no more than twenty", () => {
    expect(ruleProblems([])).toEqual(["Add at least one rule."]);
    expect(ruleProblems(saved)).toEqual([]);
    let many = saved;
    while (canAddRule(many)) many = addRule(many);
    expect(many).toHaveLength(20);
    expect(addRule(many)).toHaveLength(20);
  });

  it("are said in words", () => {
    expect(describeRule({ tag: "algebra", difficulty: "easy", count: 4 })).toBe(
      "4 easy questions tagged algebra",
    );
    expect(describeRule({ tag: null, difficulty: null, count: 1 })).toBe("1 question");
  });
});
