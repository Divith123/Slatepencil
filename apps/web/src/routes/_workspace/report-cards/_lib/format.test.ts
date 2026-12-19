import { describe, expect, it } from "vitest";

import { attendanceLine, coverOf, outcomeLine, subjectsOf } from "./format";
import type { ReportCard } from "./types";

const counts = {
  from: "2026-04-01",
  to: "2026-10-11",
  percent: null,
  marked: 0,
  present: 0,
  late: 0,
  absent: 0,
  leave: 0,
};

describe("what became of a student", () => {
  it("is told in a line", () => {
    expect(outcomeLine({ kind: "promoted", movedTo: "Class 6 · A" })).toBe(
      "Moved up to Class 6 · A",
    );
    expect(outcomeLine({ kind: "repeated", movedTo: "Class 5 · A" })).toBe("Stays in Class 5 · A");
    expect(outcomeLine({ kind: "graduated", movedTo: "" })).toBe("Graduated");
    expect(outcomeLine({ kind: "left", movedTo: "" })).toBe("Left");
  });
});

describe("what a card covers", () => {
  const year = { id: "y", name: "2026–27", startDate: "2026-04-01", endDate: "2027-03-31" };
  it("names the term and the year, or the year alone", () => {
    expect(coverOf({ year, term: null })).toBe("2026–27");
    expect(coverOf({ year, term: { ...year, id: "t", name: "Term 1" } })).toBe("Term 1 · 2026–27");
  });
});

describe("attendance in a line", () => {
  it("says so when no day was marked, not 0%", () => {
    expect(attendanceLine(counts)).toBe("Not marked");
  });

  it("gives the share, the days there out of those marked, and what was missed", () => {
    expect(
      attendanceLine({
        ...counts,
        percent: 92,
        marked: 50,
        present: 44,
        late: 2,
        absent: 3,
        leave: 1,
      }),
    ).toBe("92% · 46 of 50 days (2 late, 3 absent, 1 on leave)");
  });

  it("leaves out the brackets when nothing was missed", () => {
    expect(
      attendanceLine({
        ...counts,
        percent: 100,
        marked: 10,
        present: 10,
        late: 0,
        absent: 0,
        leave: 0,
      }),
    ).toBe("100% · 10 of 10 days");
  });
});

const entry = (subjects: string[]) =>
  ({
    subjects: subjects.map((subject) => ({ subject })),
  }) as unknown as ReportCard["exams"][number];

describe("the subjects of a card", () => {
  it("are each listed once, in the order they are first met", () => {
    expect(
      subjectsOf({ exams: [entry(["Maths", "English"]), entry(["Science", "Maths"])] }),
    ).toEqual(["Maths", "English", "Science"]);
  });

  it("are none for a card with no exams", () => {
    expect(subjectsOf({ exams: [] })).toEqual([]);
  });
});
