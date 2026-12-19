import { describe, expect, it } from "vitest";

import { proposedDay, usualDay, usualHours } from "./day-plan";

const minutes = (time: string) => Number(time.slice(0, 2)) * 60 + Number(time.slice(3));
const length = (day: { start: string; end: string }) => minutes(day.end) - minutes(day.start);

describe("the usual day", () => {
  it("is a morning for a school and an evening for a coaching centre", () => {
    expect(usualHours("school", "k12", "IN")).toEqual({ startTime: "08:30", endTime: "15:00" });
    expect(usualHours("training", "coaching", "IN")).toEqual({
      startTime: "16:00",
      endTime: "20:00",
    });
    expect(usualHours("training", "language", "IN").startTime).toBe("17:30");
  });

  it("is shorter for the youngest, and longer for a university", () => {
    expect(usualHours("school", "preschool", "IN")).toEqual({
      startTime: "09:00",
      endTime: "12:30",
    });
    expect(usualHours("university", "university", "IN").endTime).toBe("17:00");
  });

  it("starts earlier or later where schools do, and the whole day moves with it", () => {
    expect(usualDay("school", "k12", "US").start).toBe("08:00");
    expect(usualDay("school", "k12", "GB").start).toBe("08:45");
    expect(usualDay("school", "k12", "SG").start).toBe("07:30");
    const england = usualDay("school", "k12", "GB");
    const india = usualDay("school", "k12", "IN");
    expect(length(england)).toBe(length(india));
  });

  it("does not move a university's day with a school's custom", () => {
    expect(usualDay("university", "university", "US").start).toBe("09:00");
  });

  it("falls back to an all-round day for a kind nobody knows", () => {
    expect(usualDay(null, "", "").lessons).toBe(6);
    expect(usualDay("school", "nonsense", "IN").start).toBe("09:00");
  });

  it("has a valid, ordered day for every kind", () => {
    for (const kind of [
      "k12",
      "primary",
      "preschool",
      "degree-college",
      "university",
      "coaching",
      "skills",
      "other",
    ]) {
      const day = usualDay(null, kind, "IN");
      expect(day.end > day.start, kind).toBe(true);
      expect(day.lessons).toBeGreaterThan(0);
      expect(day.lessonMinutes).toBeGreaterThan(0);
    }
  });
});

describe("the day to propose for the timetable", () => {
  it("starts when the institution says it starts", () => {
    expect(proposedDay("school", "k12", "IN", { startTime: "07:45", endTime: "14:00" }).start).toBe(
      "07:45",
    );
  });

  it("holds the usual lessons when the hours allow, with the break where it usually falls", () => {
    const day = proposedDay("school", "k12", "IN", { startTime: "08:30", endTime: "15:30" });
    expect(day).toEqual({
      start: "08:30",
      lessons: 8,
      lessonMinutes: 40,
      breakAfter: 4,
      breakMinutes: 20,
    });
  });

  it("holds fewer lessons when the day is short, and still fits inside it", () => {
    const day = proposedDay("school", "k12", "IN", { startTime: "08:00", endTime: "11:00" });
    const used = day.lessons * day.lessonMinutes + (day.breakAfter === null ? 0 : day.breakMinutes);
    expect(day.lessons).toBeLessThan(8);
    expect(used).toBeLessThanOrEqual(180);
    expect(day.lessons).toBe(4);
  });

  it("has a break only where there are lessons on both sides of it", () => {
    // 100 minutes holds two 40-minute lessons and the 20-minute break between them.
    const two = proposedDay("school", "k12", "IN", { startTime: "08:00", endTime: "09:40" });
    expect(two.lessons).toBe(2);
    expect(two.breakAfter).toBe(1);
    // 90 minutes does not, so it is one lesson and no break.
    const one = proposedDay("school", "k12", "IN", { startTime: "08:00", endTime: "09:30" });
    expect(one.lessons).toBe(1);
    expect(one.breakAfter).toBeNull();
  });

  it("never proposes a break after the last lesson", () => {
    for (const end of ["09:00", "10:00", "11:00", "12:00", "13:00", "15:00", "17:00"]) {
      const day = proposedDay("school", "k12", "IN", { startTime: "08:00", endTime: end });
      if (day.breakAfter !== null) expect(day.breakAfter).toBeLessThan(day.lessons);
    }
  });

  it("gives a coaching centre its sessions with no break", () => {
    const day = proposedDay("training", "coaching", "IN", { startTime: "16:00", endTime: "20:00" });
    expect(day).toEqual({
      start: "16:00",
      lessons: 2,
      lessonMinutes: 90,
      breakAfter: null,
      breakMinutes: 20,
    });
  });

  it("always proposes at least one lesson", () => {
    expect(
      proposedDay("university", "university", "IN", { startTime: "09:00", endTime: "09:10" })
        .lessons,
    ).toBe(1);
  });

  it("proposes the usual day when the hours are missing or make no sense", () => {
    const usual = usualDay("school", "k12", "IN");
    for (const hours of [
      undefined,
      {},
      { startTime: "", endTime: "" },
      { startTime: "16:00", endTime: "08:00" },
      { startTime: "x", endTime: "y" },
    ]) {
      const day = proposedDay("school", "k12", "IN", hours);
      expect(day.start).toBe(usual.start);
      expect(day.lessons).toBe(usual.lessons);
    }
  });
});
