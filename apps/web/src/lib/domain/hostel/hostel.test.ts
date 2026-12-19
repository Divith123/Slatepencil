import { describe, expect, it } from "vitest";

import {
  HOSTEL_LIMITS,
  awayOn,
  canCancel,
  canDecide,
  leaveNights,
  leaveProblems,
  needsAttention,
  nightCounts,
  nightState,
} from "./hostel.js";

describe("the nights a leave covers", () => {
  const leave = { leavesOn: "2026-11-06", returnsOn: "2026-11-09" };

  it("counts the nights away, not the days named", () => {
    expect(leaveNights(leave)).toBe(3);
    expect(leaveNights({ leavesOn: "2026-11-06", returnsOn: "2026-11-07" })).toBe(1);
  });

  it("is away from the night they leave until the night before they are back", () => {
    expect(awayOn(leave, "2026-11-05")).toBe(false);
    expect(awayOn(leave, "2026-11-06")).toBe(true);
    expect(awayOn(leave, "2026-11-08")).toBe(true);
    expect(awayOn(leave, "2026-11-09")).toBe(false);
  });

  it("counts nights across a month and a leap day", () => {
    expect(leaveNights({ leavesOn: "2028-02-28", returnsOn: "2028-03-01" })).toBe(2);
    expect(leaveNights({ leavesOn: "2026-12-30", returnsOn: "2027-01-02" })).toBe(3);
  });
});

describe("what a night shows for a resident", () => {
  it("lets what the person on duty recorded win over a leave", () => {
    expect(nightState("present", true)).toBe("present");
    expect(nightState("absent", false)).toBe("absent");
  });

  it("shows an approved leave when nothing was recorded", () => {
    expect(nightState(null, true)).toBe("on_leave");
  });

  it("never treats a resident nobody has accounted for as safe", () => {
    expect(nightState(null, false)).toBe("waiting");
  });
});

describe("what makes a leave fit to save", () => {
  const today = "2026-11-05";
  const problems = (leavesOn: string, returnsOn: string) =>
    leaveProblems({ leavesOn, returnsOn, today });

  it("accepts one that starts today or later and ends after it starts", () => {
    expect(problems("2026-11-05", "2026-11-06")).toEqual([]);
    expect(problems("2026-11-20", "2026-11-23")).toEqual([]);
  });

  it("asks for both days", () => {
    expect(problems("", "2026-11-06")).toEqual(["Choose the day they leave."]);
    expect(problems("2026-11-06", "nonsense")).toEqual(["Choose the day they are back."]);
  });

  it("refuses a start in the past", () => {
    expect(problems("2026-11-04", "2026-11-06")).toContain("A leave cannot start in the past.");
  });

  it("wants them back after they leave", () => {
    expect(problems("2026-11-08", "2026-11-08")).toContain(
      "They must be back after the day they leave.",
    );
    expect(problems("2026-11-08", "2026-11-07")).toContain(
      "They must be back after the day they leave.",
    );
  });

  it("stops at the longest leave", () => {
    const longest = HOSTEL_LIMITS.leaveMaxNights;
    expect(problems("2026-11-05", "2027-02-03")).toEqual([]);
    expect(leaveNights({ leavesOn: "2026-11-05", returnsOn: "2027-02-03" })).toBe(longest);
    expect(problems("2026-11-05", "2027-02-04")).toContain(
      `A leave can be at most ${longest} nights.`,
    );
  });
});

describe("where a leave can still go", () => {
  it("is decided once, while it is requested", () => {
    expect(canDecide("requested")).toBe(true);
    expect(canDecide("approved")).toBe(false);
    expect(canDecide("rejected")).toBe(false);
    expect(canDecide("cancelled")).toBe(false);
  });

  it("can be called off until it is rejected or already off", () => {
    expect(canCancel("requested")).toBe(true);
    expect(canCancel("approved")).toBe(true);
    expect(canCancel("rejected")).toBe(false);
    expect(canCancel("cancelled")).toBe(false);
  });
});

describe("how a night adds up", () => {
  it("counts each kind of row, and every row exactly once", () => {
    const rows = (["present", "present", "absent", "on_leave", "waiting", "waiting"] as const).map(
      (state) => ({ state }),
    );
    expect(nightCounts(rows)).toEqual({ present: 2, absent: 1, onLeave: 1, waiting: 2 });
    expect(nightCounts([])).toEqual({ present: 0, absent: 0, onLeave: 0, waiting: 0 });
  });

  it("flags the residents someone still has to deal with", () => {
    expect(needsAttention("waiting")).toBe(true);
    expect(needsAttention("absent")).toBe(true);
    expect(needsAttention("present")).toBe(false);
    expect(needsAttention("on_leave")).toBe(false);
  });
});
