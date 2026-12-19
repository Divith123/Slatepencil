import { describe, expect, it } from "vitest";

import {
  ageText,
  daysSince,
  emptyColumn,
  sinceWhen,
  withChanged,
  withMoved,
  withoutRecords,
  withPage,
  type Columns,
} from "./board-state";
import type { Applicant, ApplicantStage } from "./types";

const STAGES: ApplicantStage[] = [
  "enquiry",
  "applied",
  "offered",
  "accepted",
  "enrolled",
  "declined",
  "withdrawn",
];

const applicant = (
  id: string,
  stage: ApplicantStage,
  extra: Partial<Applicant> = {},
): Applicant => ({
  id,
  firstName: id,
  lastName: "",
  gender: null,
  dateOfBirth: null,
  guardianName: "",
  guardianRelation: "guardian",
  phone: "",
  email: "",
  address: "",
  classId: null,
  className: null,
  offerSectionId: null,
  offerSectionName: null,
  stage,
  source: "walk-in",
  campaign: "",
  ownerId: null,
  ownerName: "",
  contactedOn: null,
  enquiredOn: "2026-01-01",
  appliedOn: null,
  offeredOn: null,
  closedReason: "",
  studentId: null,
  nextStages: [],
  papers: { total: 0, verified: 0 },
  ...extra,
});

function board(
  placed: Partial<Record<ApplicantStage, Applicant[]>>,
  totals: Partial<Record<ApplicantStage, number>> = {},
): Columns {
  return Object.fromEntries(
    STAGES.map((stage) => {
      const items = placed[stage] ?? [];
      return [stage, { ...emptyColumn(), items, total: totals[stage] ?? items.length }];
    }),
  ) as Columns;
}

describe("a record moving between columns", () => {
  it("leaves one column and tops the other, and both counts follow", () => {
    const before = board({
      enquiry: [applicant("a", "enquiry"), applicant("b", "enquiry")],
      applied: [applicant("c", "applied")],
    });
    const after = withMoved(
      before,
      applicant("a", "applied", { nextStages: ["offered"] }),
      "enquiry",
    );
    expect(after.enquiry.items.map((item) => item.id)).toEqual(["b"]);
    expect(after.applied.items.map((item) => item.id)).toEqual(["a", "c"]);
    expect([after.enquiry.total, after.applied.total]).toEqual([1, 2]);
    expect(after.applied.items[0]?.nextStages).toEqual(["offered"]);
  });

  it("counts a record that was not loaded, so the column's total still falls", () => {
    const before = board({ enquiry: [applicant("a", "enquiry")] }, { enquiry: 40, applied: 3 });
    const after = withMoved(before, applicant("zzz", "applied"), "enquiry");
    expect([after.enquiry.total, after.applied.total]).toEqual([39, 4]);
  });

  it("does not show a record twice if it is already there", () => {
    const before = board({ applied: [applicant("a", "applied")] });
    expect(withMoved(before, applicant("a", "applied"), "enquiry").applied.items).toHaveLength(1);
  });

  it("never lets a count go below zero", () => {
    const after = withMoved(board({}), applicant("a", "applied"), "enquiry");
    expect(after.enquiry.total).toBe(0);
  });

  it("does not change the board it was given", () => {
    const before = board({ enquiry: [applicant("a", "enquiry")] });
    withMoved(before, applicant("a", "applied"), "enquiry");
    expect(before.enquiry.items).toHaveLength(1);
  });

  it("only updates the record when the stage is the same", () => {
    const before = board({ enquiry: [applicant("a", "enquiry"), applicant("b", "enquiry")] });
    const after = withMoved(before, applicant("a", "enquiry", { phone: "999" }), "enquiry");
    expect(after.enquiry.items.map((item) => item.phone)).toEqual(["999", ""]);
    expect(after.enquiry.total).toBe(2);
  });
});

describe("a record changing in place", () => {
  it("is replaced where it stands", () => {
    const before = board({ applied: [applicant("a", "applied")] });
    expect(
      withChanged(before, applicant("a", "applied", { phone: "1" })).applied.items[0]?.phone,
    ).toBe("1");
  });

  it("is ignored if the board does not hold it", () => {
    const before = board({});
    expect(withChanged(before, applicant("a", "applied"))).toBe(before);
  });
});

describe("records deleted", () => {
  it("go from every column and the counts fall by how many went", () => {
    const before = board({
      enquiry: [applicant("a", "enquiry"), applicant("b", "enquiry")],
      applied: [applicant("c", "applied")],
    });
    const after = withoutRecords(before, ["a", "c", "nobody"]);
    expect(after.enquiry.items.map((item) => item.id)).toEqual(["b"]);
    expect([after.enquiry.total, after.applied.total]).toEqual([1, 0]);
  });
});

describe("another page of a column", () => {
  it("is added after what is there, with the new total", () => {
    const column = {
      ...emptyColumn(),
      items: [applicant("a", "enquiry")],
      total: 3,
      loading: true,
    };
    const next = withPage(column, [applicant("b", "enquiry"), applicant("c", "enquiry")], 3);
    expect(next.items.map((item) => item.id)).toEqual(["a", "b", "c"]);
    expect(next.loading).toBe(false);
  });

  it("skips a record the column already shows", () => {
    const column = { ...emptyColumn(), items: [applicant("a", "enquiry")], total: 2 };
    expect(
      withPage(column, [applicant("a", "enquiry"), applicant("b", "enquiry")], 2).items,
    ).toHaveLength(2);
  });
});

describe("how long a record has been where it is", () => {
  const now = new Date(2026, 9, 11, 3, 0);

  it("counts whole days", () => {
    expect(daysSince("2026-10-11", now)).toBe(0);
    expect(daysSince("2026-10-10", now)).toBe(1);
    expect(daysSince("2026-09-11", now)).toBe(30);
  });

  it("is not thrown by a clock change", () => {
    expect(daysSince("2026-03-01", new Date(2026, 3, 1, 0, 30))).toBe(31);
  });

  it("is never negative", () => {
    expect(daysSince("2027-01-01", now)).toBe(0);
  });

  it("is written in words", () => {
    expect([ageText(0), ageText(1), ageText(12)]).toEqual(["today", "1 day", "12 days"]);
  });

  it("starts from the step that put the record in its stage", () => {
    const dates = { enquiredOn: "2026-01-01", appliedOn: "2026-02-01", offeredOn: "2026-03-01" };
    expect(sinceWhen(applicant("a", "enquiry", dates))).toBe("2026-01-01");
    expect(sinceWhen(applicant("a", "applied", dates))).toBe("2026-02-01");
    expect(sinceWhen(applicant("a", "offered", dates))).toBe("2026-03-01");
    expect(sinceWhen(applicant("a", "accepted", dates))).toBe("2026-03-01");
    expect(sinceWhen(applicant("a", "declined", dates))).toBe("2026-01-01");
  });
});
