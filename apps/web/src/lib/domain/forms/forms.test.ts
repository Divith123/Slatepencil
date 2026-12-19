import { describe, expect, it } from "vitest";

import {
  answerProblems,
  answerText,
  asksConsent,
  blankQuestion,
  cleanAnswers,
  describeRetention,
  formProblems,
  normalizeOptions,
  publishProblems,
  recipientState,
  summarise,
  type Answers,
  type FormInput,
  type FormQuestion,
} from "./index.js";

const question = (over: Partial<FormQuestion> = {}): FormQuestion => ({
  ...blankQuestion("q1abc", "text"),
  label: "What size is the shirt?",
  why: "To order the right sizes",
  ...over,
});

const form = (over: Partial<FormInput> = {}): FormInput => ({
  name: "Trip form",
  description: "",
  kind: "form",
  purpose: "So the trip can be planned and everyone fed",
  anonymous: false,
  allowChange: true,
  consentText: "",
  retentionDays: 365,
  closesOn: null,
  allClasses: true,
  classIds: [],
  reviewerIds: [],
  questions: [question()],
  ...over,
});

describe("a form being saved", () => {
  it("accepts a complete form", () => {
    expect(formProblems(form())).toEqual([]);
    expect(publishProblems(form())).toEqual([]);
  });

  it("accepts a draft that is not finished", () => {
    const draft = form({ purpose: "", questions: [question({ label: "", why: "" })] });
    expect(formProblems(draft)).toEqual([]);
    expect(publishProblems(draft)).toEqual(
      expect.arrayContaining([
        "Say what the answers are collected for.",
        "Question 1 needs the question itself.",
        "Question 1 needs the reason it is asked.",
      ]),
    );
  });

  it("needs a name and a sensible retention", () => {
    expect(formProblems(form({ name: "  " }))).toContain("Give the form a name.");
    for (const retentionDays of [0, -1, 1.5, 3651]) {
      expect(formProblems(form({ retentionDays }))).toContain(
        "Keep answers for between 1 and 3650 days.",
      );
    }
  });

  it("needs a group when it is not for everyone", () => {
    expect(formProblems(form({ allClasses: false }))).toContain(
      "Choose who it is for, or send it to everyone.",
    );
  });

  it("refuses a repeated or malformed question identity", () => {
    const twice = form({ questions: [question(), question({ label: "Another" })] });
    expect(formProblems(twice)).toContain("Question 2 has no valid identity.");
    expect(formProblems(form({ questions: [question({ id: "A B" })] }))).toContain(
      "Question 1 has no valid identity.",
    );
  });

  it("limits how much it asks", () => {
    const many = Array.from({ length: 31 }, (_, index) => question({ id: `q${index}abc` }));
    expect(formProblems(form({ questions: many }))).toContain("Ask at most 30 questions.");
  });

  it("refuses a lowest number above the highest", () => {
    const bad = question({ type: "number", min: 10, max: 2 });
    expect(formProblems(form({ questions: [bad] }))).toContain(
      "Question 1: the lowest number is above the highest.",
    );
  });

  it("will not let a consent form be anonymous", () => {
    expect(formProblems(form({ kind: "consent", anonymous: true }))).toContain(
      "A consent form has to say who agreed, so it cannot be anonymous.",
    );
  });
});

describe("a form being sent", () => {
  it("must say what it collects for and why each question is asked", () => {
    expect(publishProblems(form({ purpose: "later" }))).toContain(
      "Say what the answers are collected for.",
    );
    expect(publishProblems(form({ questions: [question({ why: "" })] }))).toContain(
      "Question 1 needs the reason it is asked.",
    );
  });

  it("needs two choices on a question that offers choices", () => {
    const one = question({ type: "choice", options: ["Yes", " yes ", ""] });
    expect(publishProblems(form({ questions: [one] }))).toContain(
      "Question 1 needs at least two choices.",
    );
  });

  it("needs consent text for a sensitive question", () => {
    const sensitive = question({ label: "Any allergies?", sensitive: true });
    expect(publishProblems(form({ questions: [sensitive] }))).toContain(
      "Question 1 is sensitive, so the form needs consent text.",
    );
    expect(
      publishProblems(
        form({ questions: [sensitive], consentText: "We keep this to look after your child." }),
      ),
    ).toEqual([]);
  });

  it("needs a consent form to say what is agreed, but not to ask questions", () => {
    expect(publishProblems(form({ kind: "consent", questions: [] }))).toContain(
      "Write what the respondent is agreeing to.",
    );
    expect(
      publishProblems(
        form({
          kind: "consent",
          questions: [],
          consentText: "Photos may be used in the newsletter.",
        }),
      ),
    ).toEqual([]);
  });

  it("needs any other kind to ask something", () => {
    expect(publishProblems(form({ questions: [] }))).toContain("Ask at least one question.");
  });

  it("holds a poll to exactly one required question and no consent text", () => {
    const poll = form({ kind: "poll", questions: [question({ required: true })] });
    expect(publishProblems(poll)).toEqual([]);
    expect(
      publishProblems({ ...poll, questions: [question(), question({ id: "q2abc" })] }),
    ).toContain("A poll asks exactly one question.");
    expect(publishProblems({ ...poll, questions: [question({ required: false })] })).toContain(
      "The question of a poll has to be required.",
    );
    expect(publishProblems({ ...poll, consentText: "Agree to this please." })).toContain(
      "A poll takes no consent text. Use a consent form to ask permission.",
    );
  });
});

describe("answers", () => {
  const questions: FormQuestion[] = [
    question({ id: "name1", required: true }),
    question({ id: "size1", type: "choice", options: ["S", "M", "L"], label: "Size" }),
    question({ id: "extra", type: "multi", options: ["Cap", "Bag"], label: "Extras" }),
    question({ id: "count", type: "number", min: 1, max: 5, label: "How many" }),
    question({ id: "when1", type: "date", label: "When" }),
    question({ id: "okay1", type: "yesNo", required: true, label: "Coming" }),
    question({ id: "rate1", type: "rating", label: "Rate" }),
  ];
  const valid = { name1: "Asha", okay1: false };

  it("accepts a complete set, and counts a plain no as an answer", () => {
    expect(answerProblems(questions, valid)).toEqual([]);
  });

  it("asks for what is required", () => {
    expect(answerProblems(questions, { name1: "  " })).toEqual([
      { id: "name1", message: "Answer this one." },
      { id: "okay1", message: "Answer this one." },
    ]);
  });

  it("refuses an answer to a question the form does not ask", () => {
    expect(answerProblems(questions, { ...valid, secret: "hello" })).toEqual([
      { id: null, message: "An answer came in for a question this form does not ask." },
    ]);
  });

  it("checks every type", () => {
    const bad = {
      ...valid,
      size1: "XL",
      extra: ["Cap", "Cap"],
      count: 9,
      when1: "2026-02-30",
      rate1: 6,
    };
    expect(answerProblems(questions, bad).map((one) => one.id)).toEqual([
      "size1",
      "extra",
      "count",
      "when1",
      "rate1",
    ]);
    expect(answerProblems(questions, { ...valid, count: "3" })[0]?.message).toBe("Enter a number.");
    expect(answerProblems(questions, { ...valid, okay1: "yes" })[0]?.message).toBe(
      "Answer yes or no.",
    );
    expect(answerProblems(questions, { ...valid, name1: "x".repeat(301) })[0]?.message).toBe(
      "Keep it under 300 characters.",
    );
  });

  it("refuses answers that are not a list", () => {
    for (const answers of [null, "x", ["a"], 4]) {
      expect(answerProblems(questions, answers)).toEqual([
        { id: null, message: "Send the answers as a list." },
      ]);
    }
  });

  it("keeps only what was asked and answered", () => {
    expect(
      cleanAnswers(questions, { name1: " Asha ", size1: "", extra: [], okay1: false, other: "x" }),
    ).toEqual({ name1: "Asha", okay1: false });
  });

  it("puts an answer in words", () => {
    expect(answerText({ type: "yesNo" }, true)).toBe("Yes");
    expect(answerText({ type: "yesNo" }, false)).toBe("No");
    expect(answerText({ type: "multi" }, ["Cap", "Bag"])).toBe("Cap; Bag");
    expect(answerText({ type: "number" }, 3)).toBe("3");
    expect(answerText({ type: "text" }, undefined)).toBe("");
  });
});

describe("a summary of answers", () => {
  const questions: FormQuestion[] = [
    question({ id: "size1", type: "choice", options: ["S", "M"], label: "Size" }),
    question({ id: "okay1", type: "yesNo", label: "Coming" }),
    question({ id: "rate1", type: "rating", label: "Rate" }),
    question({ id: "note1", type: "text", label: "Note" }),
  ];
  const answers: Answers[] = [
    { size1: "M", okay1: true, rate1: 5, note1: "newest" },
    { size1: "M", okay1: false, rate1: 4 },
    { size1: "S", rate1: 4 },
    { size1: "XL" },
  ];

  it("counts each choice, including one an older version offered", () => {
    const [size] = summarise(questions, answers);
    expect(size?.answered).toBe(4);
    expect(size?.choices).toEqual([
      { option: "S", count: 1 },
      { option: "M", count: 2 },
      { option: "XL", count: 1 },
    ]);
  });

  it("counts yes and no, averages a rating and samples text", () => {
    const [, coming, rate, note] = summarise(questions, answers);
    expect(coming?.choices).toEqual([
      { option: "Yes", count: 1 },
      { option: "No", count: 1 },
    ]);
    expect(rate?.average).toBe(4.33);
    expect(rate?.choices.map((one) => one.count)).toEqual([0, 0, 0, 2, 1]);
    expect(note?.samples).toEqual(["newest"]);
  });

  it("has no average when nothing was answered", () => {
    expect(summarise(questions, [])[2]?.average).toBeNull();
  });
});

describe("where a recipient stands", () => {
  const base = { asksConsent: true, anonymous: false, consentVersion: 2, responded: true };

  it("waits until they answer", () => {
    expect(recipientState({ ...base, responded: false, response: null })).toBe("waiting");
  });

  it("reads consent from the decision", () => {
    for (const consent of ["given", "declined", "withdrawn"] as const) {
      expect(recipientState({ ...base, response: { version: 2, consent } })).toBe(consent);
    }
  });

  it("asks to renew consent given before the text changed", () => {
    expect(recipientState({ ...base, response: { version: 1, consent: "given" } })).toBe("renew");
    expect(recipientState({ ...base, response: { version: 3, consent: "given" } })).toBe("given");
    expect(recipientState({ ...base, response: { version: 3, consent: null } })).toBe("renew");
  });

  it("does not ask a form without consent to be answered again for a new version", () => {
    expect(
      recipientState({
        ...base,
        asksConsent: false,
        response: { version: 1, consent: null },
      }),
    ).toBe("answered");
  });

  it("says erased when answers were kept for their time, but not on an anonymous form", () => {
    expect(recipientState({ ...base, response: null })).toBe("erased");
    expect(recipientState({ ...base, anonymous: true, response: null })).toBe("answered");
  });
});

describe("small helpers", () => {
  it("keeps options once each", () => {
    expect(normalizeOptions([" Cap ", "cap", "", "Bag  pack"])).toEqual(["Cap", "Bag pack"]);
  });

  it("knows what asks for consent", () => {
    expect(asksConsent({ kind: "consent", consentText: "" })).toBe(true);
    expect(asksConsent({ kind: "form", consentText: "  " })).toBe(false);
    expect(asksConsent({ kind: "survey", consentText: "I agree" })).toBe(true);
  });

  it("says how long answers are kept", () => {
    expect(describeRetention(365)).toBe("1 year");
    expect(describeRetention(730)).toBe("2 years");
    expect(describeRetention(90)).toBe("90 days");
    expect(describeRetention(1)).toBe("1 day");
  });
});
