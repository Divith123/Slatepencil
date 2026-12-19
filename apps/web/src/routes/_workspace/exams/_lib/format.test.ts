import { describe, expect, it } from "vitest";

import { examDates, markText, percentText, progressText, publishHint } from "./format";

const progress = (entered: number, expected: number, papers = 2, students = 6) => ({
  papers,
  students,
  entered,
  expected,
});

describe("marks as typed and read", () => {
  it("shows a number, A for an absence, and nothing when nothing is recorded", () => {
    expect(markText({ marks: 88, absent: false })).toBe("88");
    expect(markText({ marks: 39.5, absent: false })).toBe("39.5");
    expect(markText({ marks: 0, absent: false })).toBe("0");
    expect(markText({ marks: null, absent: true })).toBe("A");
    expect(markText(undefined)).toBe("");
    expect(markText({ marks: null, absent: false })).toBe("");
  });

  it("keeps a zero, which is a mark, apart from no entry", () => {
    expect(markText({ marks: 0, absent: false })).not.toBe(markText(undefined));
  });
});

describe("percentages", () => {
  it("drop a trailing zero and keep one decimal", () => {
    expect(percentText(89)).toBe("89%");
    expect(percentText(57.5)).toBe("57.5%");
    expect(percentText(66.666)).toBe("66.7%");
    expect(percentText(0)).toBe("0%");
  });
});

describe("how far the marking has got", () => {
  it("says so in words", () => {
    expect(progressText(progress(0, 12))).toBe("Not started");
    expect(progressText(progress(7, 12))).toBe("7 of 12 marks in");
    expect(progressText(progress(12, 12))).toBe("All marks in");
  });

  it("says nothing when there is nothing to mark", () => {
    expect(progressText(progress(0, 0, 0, 6))).toBe("");
  });
});

describe("the dates of an exam", () => {
  it("shows one day, a span, or nothing", () => {
    expect(examDates("2026-12-01", "2026-12-12")).toBe("01/12/2026 to 12/12/2026");
    expect(examDates("2026-12-01", "2026-12-01")).toBe("01/12/2026");
    expect(examDates("2026-12-01", null)).toBe("01/12/2026");
    expect(examDates(null, "2026-12-12")).toBe("12/12/2026");
    expect(examDates(null, null)).toBe("");
    expect(examDates("2026-12-01", "2026-12-12", "MM/DD/YYYY")).toBe("12/01/2026 to 12/12/2026");
    expect(examDates("2026-12-01", null, "YYYY-MM-DD")).toBe("2026-12-01");
  });
});

describe("whether results can be published, in the institution's words", () => {
  const words = { subject: "courses", person: "learners" };

  it("needs subjects, people and every mark", () => {
    expect(publishHint(progress(0, 0, 0, 6), words)).toBe(
      "Add the courses that were examined first.",
    );
    expect(publishHint(progress(0, 0, 2, 0), words)).toBe(
      "There are no learners in this group yet.",
    );
    expect(publishHint(progress(11, 12), words)).toMatch(/^1 mark is still to be entered/);
    expect(publishHint(progress(5, 12), words)).toMatch(/^7 marks are still to be entered/);
    expect(publishHint(progress(12, 12), words)).toBeNull();
  });
});
