import { describe, expect, it } from "vitest";
import {
  bumpsTurn,
  completionOf,
  homeworkMarkProblems,
  isLateHandIn,
  isMissingWork,
  type HomeworkMarkInput,
  type HomeworkMarkState,
  type HomeworkState,
} from "./homework.js";

const empty: HomeworkMarkState = { handedOn: null, note: "", feedback: "" };

const mark = (state: HomeworkState, extra: Partial<HomeworkMarkInput> = {}): HomeworkMarkInput => ({
  state,
  ...extra,
});

const all: readonly HomeworkState[] = ["assigned", "submitted", "returned", "excused"];

describe("the hand-in cycle count", () => {
  it("counts a first hand-in and every re-submission, and nothing else", () => {
    const bumping: [HomeworkState, HomeworkState][] = [
      ["assigned", "submitted"],
      ["assigned", "returned"],
      ["excused", "submitted"],
      ["excused", "returned"],
      ["returned", "submitted"],
    ];
    for (const from of all) {
      for (const to of all) {
        expect(bumpsTurn(from, to)).toBe(
          bumping.some(([one, other]) => one === from && other === to),
        );
      }
    }
  });
});

describe("what is wrong with a mark", () => {
  it("refuses returned work excused outright, so evaluated work is never rewritten", () => {
    expect(
      homeworkMarkProblems("returned", mark("excused", { note: "Away" }), empty, "2026-01-10"),
    ).toEqual(["Work that has been returned cannot be excused — take the return back first."]);
  });

  it("needs the day the work came in before it is submitted or returned", () => {
    expect(homeworkMarkProblems("assigned", mark("submitted"), empty, "2026-01-10")).toEqual([
      "Record the day the work was handed in.",
    ]);
    expect(
      homeworkMarkProblems("assigned", mark("returned", { feedback: "Good" }), empty, "2026-01-10"),
    ).toEqual(["Record the day the work was handed in."]);
    expect(
      homeworkMarkProblems(
        "assigned",
        mark("submitted", { handedOn: "2026-01-08" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual([]);
  });

  it("refuses a hand-in day after today, but allows one after the due day", () => {
    const problems = homeworkMarkProblems(
      "assigned",
      mark("submitted", { handedOn: "2026-01-12" }),
      empty,
      "2026-01-10",
    );
    expect(problems).toEqual(["The hand-in day cannot be after today."]);
    expect(
      homeworkMarkProblems(
        "assigned",
        mark("submitted", { handedOn: "2026-01-09" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual([]);
    expect(
      homeworkMarkProblems(
        "assigned",
        mark("submitted", { handedOn: "9 Jan 2026" }),
        empty,
        "2026-01-10",
      ),
    ).toContain("Write the hand-in day as YYYY-MM-DD.");
  });

  it("needs feedback to return work, and refuses feedback anywhere else", () => {
    expect(
      homeworkMarkProblems(
        "submitted",
        mark("returned", { handedOn: "2026-01-08" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual(["Returning work needs feedback for the learner."]);
    expect(
      homeworkMarkProblems(
        "submitted",
        mark("submitted", { handedOn: "2026-01-08", feedback: "Nice" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual(["Feedback is recorded when the work is returned."]);
    expect(
      homeworkMarkProblems(
        "submitted",
        mark("returned", { handedOn: "2026-01-08", feedback: "Better next time" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual([]);
  });

  it("needs its own reason to excuse work, never one left behind", () => {
    expect(homeworkMarkProblems("assigned", mark("excused"), empty, "2026-01-10")).toEqual([
      "Excusing work needs a reason.",
    ]);
    const fromStudent: HomeworkMarkState = {
      handedOn: null,
      note: "I was away",
      feedback: "",
    };
    expect(homeworkMarkProblems("assigned", mark("excused"), fromStudent, "2026-01-10")).toEqual([
      "Excusing work needs a reason.",
    ]);
    expect(
      homeworkMarkProblems(
        "assigned",
        mark("excused", { note: "Away for the term" }),
        fromStudent,
        "2026-01-10",
      ),
    ).toEqual([]);
  });

  it("keeps assigned work clean of hand-ins, notes and feedback", () => {
    expect(
      homeworkMarkProblems(
        "submitted",
        mark("assigned", { note: "x", feedback: "y" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual(["Assigned work has no note to keep.", "Assigned work has no feedback to keep."]);
    expect(
      homeworkMarkProblems(
        "assigned",
        mark("assigned", { handedOn: "2026-01-08" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual(["Assigned work has no hand-in to keep."]);
  });

  it("keeps the learner's note when the work is returned", () => {
    expect(
      homeworkMarkProblems(
        "submitted",
        mark("returned", { handedOn: "2026-01-08", feedback: "Good", note: "changed" }),
        empty,
        "2026-01-10",
      ),
    ).toEqual(["The learner's note is kept from the hand-in."]);
  });

  it("allows a correction of feedback on work already returned", () => {
    const current: HomeworkMarkState = {
      handedOn: "2026-01-08",
      note: "",
      feedback: "Good",
    };
    expect(
      homeworkMarkProblems(
        "returned",
        mark("returned", { feedback: "Good — see me" }),
        current,
        "2026-01-10",
      ),
    ).toEqual([]);
  });
});

describe("late and missing, derived from the day", () => {
  it("is late only when it came in after the due day", () => {
    expect(isLateHandIn("2026-01-09", "2026-01-08")).toBe(true);
    expect(isLateHandIn("2026-01-08", "2026-01-08")).toBe(false);
    expect(isLateHandIn("2026-01-07", "2026-01-08")).toBe(false);
    expect(isLateHandIn(null, "2026-01-08")).toBe(false);
  });

  it("is missing only when owed and past due, never when excused", () => {
    expect(isMissingWork("assigned", "2026-01-08", "2026-01-10")).toBe(true);
    expect(isMissingWork("assigned", "2026-01-10", "2026-01-10")).toBe(false);
    expect(isMissingWork("assigned", "2026-01-12", "2026-01-10")).toBe(false);
    expect(isMissingWork("excused", "2026-01-01", "2026-01-10")).toBe(false);
    expect(isMissingWork("submitted", "2026-01-01", "2026-01-10")).toBe(false);
    expect(isMissingWork("returned", "2026-01-01", "2026-01-10")).toBe(false);
  });
});

describe("how much of the work has come in", () => {
  it("counts handed in or returned, and leaves the excused out of the reckoning", () => {
    expect(
      completionOf({
        students: 10,
        submitted: 3,
        returned: 4,
        late: 1,
        missing: 2,
        excused: 1,
      }),
    ).toBe(77);
    expect(
      completionOf({ students: 4, submitted: 1, returned: 0, late: 0, missing: 3, excused: 2 }),
    ).toBe(50);
    expect(
      completionOf({ students: 3, submitted: 0, returned: 0, late: 0, missing: 0, excused: 3 }),
    ).toBeNull();
    expect(
      completionOf({ students: 0, submitted: 0, returned: 0, late: 0, missing: 0, excused: 0 }),
    ).toBeNull();
  });

  it("reads a whole percentage down, so 99.6% never reads as everything", () => {
    expect(
      completionOf({ students: 3, submitted: 2, returned: 1, late: 0, missing: 0, excused: 0 }),
    ).toBe(100);
    expect(
      completionOf({ students: 3, submitted: 2, returned: 0, late: 0, missing: 1, excused: 0 }),
    ).toBe(66);
  });
});
