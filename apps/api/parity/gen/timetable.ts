import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { dayIndex, parseDay, teachingDays } = await import("../legacy/src/timetable/rules/days.ts");
const { fromMinutes, overlaps, parseTime, planDay, toMinutes } =
  await import("../legacy/src/timetable/rules/time.ts");
const { parseIsoDate, weekDayOf } = await import("../legacy/src/shared/utils/calendar.ts");

const hhmm = (m: number) =>
  `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;

const DAYS = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const day = (r: Rng): string =>
  r.chance(0.8) ? r.pick(DAYS) : r.pick(["Monday", "MON", "", " mon", "mon ", "x", "funday"]);

writeFixture(
  "timetable_days",
  "legacy/src/timetable/rules/days.ts",
  (r) => {
    const op = r.pick(["teachingDays", "parseDay", "dayIndex"]);
    if (op === "teachingDays") {
      const pool = [...DAYS, "xyz", "", "Mon"];
      const week = r.chance(0.2) ? [] : Array.from({ length: r.int(0, 8) }, () => r.pick(pool));
      return { op, week };
    }
    return { op, day: day(r) };
  },
  (i) => {
    if (i.op === "teachingDays") return { ok: teachingDays(i.week as never) };
    if (i.op === "parseDay") return { ok: parseDay(i.day) ?? null };
    return { ok: dayIndex(i.day as never) };
  },
);

const DATES = [
  "2026-11-06",
  "2026-11-07",
  "2026-11-08",
  "2026-11-09",
  "2024-02-29",
  "2026-02-29",
  "2026-02-28",
  "2000-01-01",
  "1999-12-31",
  "2100-12-31",
  "2101-01-01",
  "2026-13-01",
  "2026-00-10",
  "2026-04-31",
  "2026-1-06",
  "2026-11-6",
  "٢٠٢٦-١١-٠٦",
  "2026-11-06 ",
  "2026-11-06\n",
  "",
  "x",
  "20261106",
];
writeFixture(
  "timetable_dates",
  "legacy/src/shared/utils/calendar.ts",
  (r) => {
    const date = r.chance(0.6)
      ? r.pick(DATES)
      : `${r.int(1998, 2102)}-${String(r.int(0, 13)).padStart(2, "0")}-${String(r.int(0, 32)).padStart(2, "0")}`;
    return { date };
  },
  (i) => {
    const date = parseIsoDate(i.date) ?? null;
    return { date, day: date === null ? null : weekDayOf(date) };
  },
);

const TIMES = [
  "08:05",
  "8:05",
  " 23:59 ",
  "00:00",
  "0:00",
  "24:00",
  "12:60",
  "19:59",
  "20:00",
  "29:00",
  "5:5",
  "123:00",
  "1:2:3",
  ":30",
  "noon",
  "",
  "８:05",
  "08:05\n",
  "08:05\u00a0",
  "+8:05",
  "08 :05",
];
const clock = (r: Rng): string =>
  `${String(r.int(0, 23)).padStart(2, "0")}:${String(r.int(0, 59)).padStart(2, "0")}`;

writeFixture(
  "timetable_time",
  "legacy/src/timetable/rules/time.ts",
  (r) => {
    const op = r.pick(["parseTime", "minutes", "overlaps", "planDay"]);
    if (op === "parseTime") {
      const text = r.chance(0.5)
        ? r.pick(TIMES)
        : `${r.int(0, 31)}:${String(r.int(0, 75)).padStart(2, "0")}`;
      return { op, text };
    }
    if (op === "minutes") return { op, time: clock(r) };
    if (op === "overlaps") {
      const span = () => {
        const a = r.int(0, 23 * 60);
        const b = Math.min(24 * 60 - 1, a + r.int(1, 120));
        return { startTime: hhmm(a), endTime: hhmm(b) };
      };
      const a = span();
      // Some pairs meet end to start exactly, in either order: the edge the rule turns on.
      const roll = r.int(0, 3);
      const b =
        roll === 0
          ? { startTime: a.endTime, endTime: "23:59" }
          : roll === 1
            ? { startTime: "00:00", endTime: a.startTime }
            : span();
      return { op, a, b };
    }
    const lessons = r.int(1, 14);
    const plan: Record<string, unknown> = {
      start: r.chance(0.7)
        ? `${String(r.int(5, 12)).padStart(2, "0")}:${r.pick(["00", "30", "45"])}`
        : clock(r),
      lessonMinutes: r.chance(0.8) ? r.pick([10, 30, 40, 45, 60]) : r.int(10, 180),
      lessons,
    };
    // A day that ends one minute before midnight, on it or past it: the edge the rule turns on.
    if (r.chance(0.25)) {
      const each = r.pick([10, 30, 45, 60]);
      const from = r.pick([1438, 1439, 1440]) - lessons * each;
      if (from >= 0) {
        plan.start = `${String(Math.floor(from / 60)).padStart(2, "0")}:${String(from % 60).padStart(2, "0")}`;
        plan.lessonMinutes = each;
      }
    }
    if (r.chance(0.6)) {
      plan.breakAfter = r.int(1, lessons + 1);
      plan.breakMinutes = r.pick([0, 5, 15, 20, 120]);
    }
    return { op, plan };
  },
  (i) => {
    if (i.op === "parseTime") return { ok: parseTime(i.text) ?? null };
    if (i.op === "minutes")
      return { ok: [toMinutes(i.time as string), fromMinutes(toMinutes(i.time as string))] };
    if (i.op === "overlaps") return { ok: overlaps(i.a as never, i.b as never) };
    return { ok: planDay(i.plan as never) ?? null };
  },
);
