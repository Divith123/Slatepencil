import { describe, expect, it } from "vitest";
import { blankQuestion, publishProblems, type FormInput } from "@/lib/domain/forms";

import {
  addQuestion,
  changeQuestion,
  moveQuestion,
  newQuestionId,
  removeQuestion,
  retype,
  sameDraft,
} from "./draft";

const q = (id: string) => ({ ...blankQuestion(id), label: id });

describe("the questions being written", () => {
  it("makes identities the server accepts", () => {
    for (let at = 0; at < 50; at += 1) expect(newQuestionId()).toMatch(/^[a-z0-9]{3,16}$/);
    expect(new Set(Array.from({ length: 200 }, newQuestionId)).size).toBe(200);
  });

  it("adds a blank question of the type asked, at the end", () => {
    const next = addQuestion([q("aaa")], "choice");
    expect(next).toHaveLength(2);
    expect(next[1]).toMatchObject({ type: "choice", label: "", options: ["", ""] });
  });

  it("changes one question and leaves the rest", () => {
    const next = changeQuestion([q("aaa"), q("bbb")], "bbb", { label: "Changed" });
    expect(next.map((one) => one.label)).toEqual(["aaa", "Changed"]);
  });

  it("moves a question one place and stays put at either end", () => {
    const list = [q("aaa"), q("bbb"), q("ccc")];
    expect(moveQuestion(list, "bbb", -1).map((one) => one.id)).toEqual(["bbb", "aaa", "ccc"]);
    expect(moveQuestion(list, "bbb", 1).map((one) => one.id)).toEqual(["aaa", "ccc", "bbb"]);
    expect(moveQuestion(list, "aaa", -1).map((one) => one.id)).toEqual(["aaa", "bbb", "ccc"]);
    expect(moveQuestion(list, "ccc", 1).map((one) => one.id)).toEqual(["aaa", "bbb", "ccc"]);
    expect(moveQuestion(list, "zzz", 1)).toHaveLength(3);
  });

  it("removes a question", () => {
    expect(removeQuestion([q("aaa"), q("bbb")], "aaa").map((one) => one.id)).toEqual(["bbb"]);
  });

  it("keeps only what the new type uses", () => {
    const choice = { ...blankQuestion("aaa", "choice"), options: ["S", "M"] };
    expect(retype(choice, "text")).toMatchObject({ type: "text", options: [] });
    expect(retype({ ...blankQuestion("bbb", "number"), min: 1, max: 5 }, "text")).toMatchObject({
      min: null,
      max: null,
    });
    expect(retype({ ...blankQuestion("ccc"), label: "Size" }, "multi")).toMatchObject({
      type: "multi",
      options: ["", ""],
      label: "Size",
    });
    expect(retype(choice, "multi").options).toEqual(["S", "M"]);
  });
});

describe("telling a draft from what was saved", () => {
  const form: FormInput = {
    name: "Trip",
    description: "",
    kind: "form",
    purpose: "",
    anonymous: false,
    allowChange: true,
    consentText: "",
    retentionDays: 365,
    closesOn: null,
    allClasses: true,
    classIds: [],
    reviewerIds: [],
    questions: [q("aaa")],
  };

  it("sees a change anywhere", () => {
    expect(sameDraft(form, { ...form })).toBe(true);
    expect(sameDraft(form, { ...form, name: "Trip 2" })).toBe(false);
    expect(
      sameDraft(form, { ...form, questions: changeQuestion(form.questions, "aaa", { why: "x" }) }),
    ).toBe(false);
  });

  it("is what the rules judge, so the screen and the server agree", () => {
    expect(publishProblems(form)).toContain("Say what the answers are collected for.");
  });
});
