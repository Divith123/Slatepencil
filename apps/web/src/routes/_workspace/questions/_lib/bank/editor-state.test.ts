import { describe, expect, it } from "vitest";
import type { QuestionVersionDto } from "@/lib/domain/questions";

import {
  addChoice,
  addTag,
  blankFields,
  canAddChoice,
  canRemoveChoice,
  fieldsFromVersion,
  markCorrect,
  problemsOf,
  removeChoice,
  removeTag,
  sameFields,
  toInput,
} from "./editor-state";

const version = (over: Partial<QuestionVersionDto> = {}): QuestionVersionDto => ({
  id: "v1",
  version: 1,
  status: "draft",
  stem: "What is 2 + 2?",
  explanation: "",
  difficulty: "easy",
  tags: ["sums"],
  marks: 1,
  options: [
    { id: "a", text: "4", correct: true },
    { id: "b", text: "5", correct: false },
  ],
  createdByName: "Asha",
  submittedByName: "",
  submittedAt: null,
  reviewedByName: "",
  reviewedAt: null,
  reviewNote: "",
  selfApproved: false,
  ownWork: true,
  mayChange: true,
  ...over,
});

describe("the fields of a question being written", () => {
  it("start with two empty choices and ask for everything before they may be sent", () => {
    const blank = blankFields();
    expect(blank.options).toHaveLength(2);
    expect(problemsOf(blank)).toEqual(
      expect.arrayContaining(["Write the question.", "Fill in every choice."]),
    );
  });

  it("come from a version with its choice ids kept, and send those ids back", () => {
    const fields = fieldsFromVersion(version());
    expect(fields.options.map((option) => option.key)).toEqual(["a", "b"]);
    expect(toInput(fields).options).toEqual([
      { id: "a", text: "4", correct: true },
      { id: "b", text: "5", correct: false },
    ]);
    expect(problemsOf(fields)).toEqual([]);
  });

  it("send a choice added on screen without an id", () => {
    const added = addChoice(fieldsFromVersion(version()));
    expect(toInput(added).options[2]).toEqual({ text: "", correct: false });
  });

  it("keep a version with no choices usable by opening two empty ones", () => {
    expect(fieldsFromVersion(version({ options: [] })).options).toHaveLength(2);
  });

  it("know when a save would change nothing, whatever order the tags were typed in", () => {
    const saved = fieldsFromVersion(version({ tags: ["a", "b"] }));
    expect(sameFields(saved, fieldsFromVersion(version({ tags: ["a", "b"] })))).toBe(true);
    expect(sameFields(saved, { ...saved, tags: ["A ", "b"] })).toBe(true);
    expect(sameFields(saved, { ...saved, stem: "Changed" })).toBe(false);
    expect(sameFields(saved, { ...saved, tags: ["b", "a"] })).toBe(false);
    expect(sameFields(saved, markCorrect(saved, "b"))).toBe(false);
  });
});

describe("the choices", () => {
  it("have exactly one right answer at a time", () => {
    const fields = markCorrect(fieldsFromVersion(version()), "b");
    expect(fields.options.map((option) => option.correct)).toEqual([false, true]);
  });

  it("stay between two and six", () => {
    let fields = fieldsFromVersion(version());
    expect(canRemoveChoice(fields)).toBe(false);
    expect(removeChoice(fields, "a")).toBe(fields);
    while (canAddChoice(fields)) fields = addChoice(fields);
    expect(fields.options).toHaveLength(6);
    expect(addChoice(fields)).toBe(fields);
    expect(removeChoice(fields, "a").options).toHaveLength(5);
  });
});

describe("the tags", () => {
  it("are kept as the server keeps them: trimmed, lower case, once each", () => {
    let fields = blankFields();
    fields = addTag(fields, "  Algebra ");
    fields = addTag(fields, "algebra");
    fields = addTag(fields, "   ");
    expect(fields.tags).toEqual(["algebra"]);
    expect(removeTag(fields, "algebra").tags).toEqual([]);
  });

  it("stop at eight, and a long one is cut to forty characters", () => {
    let fields = blankFields();
    for (let n = 0; n < 12; n += 1) fields = addTag(fields, `tag ${n}`);
    expect(fields.tags).toHaveLength(8);
    expect(addTag(blankFields(), "x".repeat(60)).tags[0]).toHaveLength(40);
  });
});
