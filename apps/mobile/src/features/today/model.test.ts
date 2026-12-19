import { describe, expect, test } from "vitest";

import { bucketOf, measuresOf, toTodayTask, type ApiTask } from "./model";

const api: ApiTask = {
  id: "t1",
  title: "Call the parent",
  body: "Ask about the absence.\nSecond line",
  status: "todo",
  dueOn: "2026-11-04",
  overdue: false,
  targetType: "student",
  recordName: "Asha Rao",
};

describe("a task from the API", () => {
  test("becomes a Today row that names its record and keeps the first line of its body", () => {
    const task = toTodayTask(api);
    expect(task.preview).toBe("Ask about the absence.");
    expect(task.details).toEqual([{ label: "About", value: "Asha Rao" }]);
    expect(task.state).toBe("open");
    expect(toTodayTask({ ...api, status: "done" }).state).toBe("done");
    expect(toTodayTask({ ...api, overdue: true }).details.at(-1)).toEqual({
      label: "Status",
      value: "Overdue",
    });
  });
});

describe("bucketOf", () => {
  const base = toTodayTask(api);
  test("groups tasks by state and due day", () => {
    expect(bucketOf({ ...base, dueOn: "2026-11-04" }, "2026-11-04")).toBe("needs");
    expect(bucketOf({ ...base, dueOn: "2026-11-02" }, "2026-11-04")).toBe("needs");
    expect(bucketOf({ ...base, dueOn: "2026-11-09" }, "2026-11-04")).toBe("soon");
    expect(bucketOf({ ...base, dueOn: null }, "2026-11-04")).toBe("needs");
    expect(bucketOf({ ...base, state: "waiting" }, "2026-11-04")).toBe("waiting");
    expect(bucketOf({ ...base, state: "done" }, "2026-11-04")).toBe("done");
  });
});

describe("the day's figures", () => {
  test("are absent for a module the person may not see, and never divide by nothing", () => {
    expect(measuresOf(null, null)).toEqual({ collected: null, registers: null });
    expect(measuresOf({ charged: 0, collected: 0 }, null).collected).toBeNull();
    expect(measuresOf({ charged: 200, collected: 50 }, null).collected).toEqual({
      value: 50,
      of: 200,
    });
  });

  test("count a register as taken when every learner is marked", () => {
    const registers = measuresOf(null, {
      rows: [
        { students: 10, marked: 10 },
        { students: 8, marked: 3 },
        { students: 0, marked: 0 },
      ],
    }).registers;
    expect(registers).toEqual({ value: 1, of: 2 });
  });
});
