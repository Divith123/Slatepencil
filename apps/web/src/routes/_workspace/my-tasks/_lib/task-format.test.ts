import { describe, expect, it } from "vitest";

import { groupTasks, needsMeToday, TARGETS, type MyTask } from "./task-format";

const task = (over: Partial<MyTask>): MyTask => ({
  id: "t1",
  title: "Call the family back",
  body: "",
  status: "todo",
  dueOn: null,
  overdue: false,
  targetType: "applicant",
  targetId: "a1",
  recordName: "Aarav Sharma",
  canEdit: true,
  ...over,
});

describe("where each open task sits against the day", () => {
  it("keeps late work first, today beside it, and the rest in the order it came", () => {
    const groups = groupTasks(
      [
        task({ id: "1", dueOn: "2026-10-25" }),
        task({ id: "2", dueOn: null }),
        task({ id: "3", dueOn: "2026-10-20" }),
        task({ id: "4", dueOn: "2026-10-19", overdue: true }),
        task({ id: "5", dueOn: "2026-10-21" }),
        task({ id: "6", dueOn: "2026-10-18", overdue: true }),
      ],
      "2026-10-20",
    );
    expect(groups.overdue.map((item) => item.id)).toEqual(["4", "6"]);
    expect(groups.today.map((item) => item.id)).toEqual(["3"]);
    expect(groups.comingUp.map((item) => item.id)).toEqual(["1", "5"]);
    expect(groups.noDate.map((item) => item.id)).toEqual(["2"]);
  });

  it("leaves out nothing when a person has no dated work at all", () => {
    const groups = groupTasks([task({ dueOn: null })], "2026-10-20");
    expect(groups.overdue).toEqual([]);
    expect(groups.noDate).toHaveLength(1);
  });
});

describe("the address the record behind a task opens at", () => {
  it("names each kind the way the API does", () => {
    expect(TARGETS.student.segment).toBe("students");
    expect(TARGETS.staff.segment).toBe("staff");
    expect(TARGETS.applicant.segment).toBe("applicants");
  });

  it("leads to the record's own page", () => {
    expect(TARGETS.student.href("s1")).toBe("/students/s1");
    expect(TARGETS.staff.href("f1")).toBe("/staff/f1");
    expect(TARGETS.applicant.href("a1")).toBe("/admissions/a1");
  });
});

describe("what needs the person today", () => {
  const day = "2026-10-20";

  it("puts late work before what is due today, and leaves the rest for My tasks", () => {
    const { shown, more } = needsMeToday(
      [
        task({ id: "soon", dueOn: "2026-10-25" }),
        task({ id: "today", dueOn: day }),
        task({ id: "late", dueOn: "2026-10-18", overdue: true }),
        task({ id: "none", dueOn: null }),
      ],
      day,
      5,
    );
    expect(shown.map((entry) => entry.id)).toEqual(["late", "today"]);
    expect(more).toBe(0);
  });

  it("shows a few and counts the others", () => {
    const tasks = ["1", "2", "3", "4", "5"].map((id) =>
      task({ id, dueOn: "2026-10-01", overdue: true }),
    );
    const { shown, more } = needsMeToday(tasks, day, 3);
    expect(shown.map((entry) => entry.id)).toEqual(["1", "2", "3"]);
    expect(more).toBe(2);
  });

  it("is empty when nothing is late or due", () => {
    expect(needsMeToday([task({ dueOn: null })], day, 3)).toEqual({ shown: [], more: 0 });
    expect(needsMeToday([], day, 3)).toEqual({ shown: [], more: 0 });
  });
});
