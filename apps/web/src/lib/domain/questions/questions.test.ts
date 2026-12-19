import { describe, expect, it } from "vitest";

import {
  QUESTION_LIMITS,
  blueprintProblems,
  meetsRule,
  normalizeTags,
  questionProblems,
  type QuestionFields,
} from "./questions.js";

const good: QuestionFields = {
  stem: "What is 7 x 8?",
  explanation: "",
  difficulty: "easy",
  tags: ["times tables"],
  marks: 1,
  options: [
    { text: "54", correct: false },
    { text: "56", correct: true },
    { text: "64", correct: false },
  ],
};

describe("what makes a question fit to send for review", () => {
  it("accepts a complete multiple-choice question", () => {
    expect(questionProblems(good)).toEqual([]);
  });

  it("asks for the question itself", () => {
    expect(questionProblems({ ...good, stem: "   " })).toContain("Write the question.");
  });

  it("wants between two and six choices, none empty and none the same", () => {
    expect(questionProblems({ ...good, options: good.options.slice(0, 1) })[0]).toMatch(
      /between 2/,
    );
    const seven = Array.from({ length: 7 }, (_, n) => ({ text: `c${n}`, correct: n === 0 }));
    expect(questionProblems({ ...good, options: seven })).toContainEqual(
      expect.stringMatching(/between 2 and 6/),
    );
    const blank = [...good.options.slice(0, 2), { text: " ", correct: false }];
    expect(questionProblems({ ...good, options: blank })).toContain("Fill in every choice.");
    const twin = [...good.options, { text: " 56 ", correct: false }];
    expect(questionProblems({ ...good, options: twin })).toContain(
      "Two choices say the same thing.",
    );
  });

  it("wants exactly one correct choice", () => {
    const none = good.options.map((option) => ({ ...option, correct: false }));
    const two = good.options.map((option) => ({ ...option, correct: option.text !== "54" }));
    for (const options of [none, two])
      expect(questionProblems({ ...good, options })).toContain(
        "Mark exactly one choice as correct.",
      );
  });

  it("keeps marks, tags and lengths inside their limits", () => {
    expect(questionProblems({ ...good, marks: 0 })).toHaveLength(1);
    expect(questionProblems({ ...good, marks: QUESTION_LIMITS.maxMarks + 1 })).toHaveLength(1);
    expect(questionProblems({ ...good, marks: 1.5 })).toHaveLength(1);
    const many = Array.from({ length: QUESTION_LIMITS.tags + 1 }, (_, n) => `tag ${n}`);
    expect(questionProblems({ ...good, tags: many })).toHaveLength(1);
    expect(questionProblems({ ...good, stem: "x".repeat(QUESTION_LIMITS.stem + 1) })).toHaveLength(
      1,
    );
  });
});

describe("tags", () => {
  it("are kept trimmed, lower case and once each", () => {
    expect(normalizeTags([" Algebra ", "algebra", "", "Fractions  and   decimals"])).toEqual([
      "algebra",
      "fractions and decimals",
    ]);
  });
});

describe("blueprint rules", () => {
  it("need at least one rule, each drawing a sensible number", () => {
    expect(blueprintProblems([])).toContain("Add at least one rule.");
    expect(blueprintProblems([{ tag: null, difficulty: null, count: 0 }])).toHaveLength(1);
    expect(blueprintProblems([{ tag: "algebra", difficulty: "hard", count: 5 }])).toEqual([]);
  });

  it("match an approved question by tag and difficulty, either left open", () => {
    const question = { tags: ["algebra", "equations"], difficulty: "medium" } as const;
    expect(meetsRule(question, { tag: null, difficulty: null, count: 1 })).toBe(true);
    expect(meetsRule(question, { tag: "Algebra", difficulty: null, count: 1 })).toBe(true);
    expect(meetsRule(question, { tag: "geometry", difficulty: null, count: 1 })).toBe(false);
    expect(meetsRule(question, { tag: "algebra", difficulty: "hard", count: 1 })).toBe(false);
    expect(meetsRule(question, { tag: null, difficulty: "medium", count: 1 })).toBe(true);
  });
});
