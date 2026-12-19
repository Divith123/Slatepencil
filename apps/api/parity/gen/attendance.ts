import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { diffMarks, parseMarks, saveOptionsOf, splitMarks } =
  await import("../legacy/src/attendance/attendance-shared.ts");
const { describeChange } = await import("../legacy/src/attendance/attendance-period-data.ts");
const { attendancePercent, parseStatus, statusLabel } =
  await import("../legacy/src/attendance/status.ts");
const { isWorkingDay } = await import("../legacy/src/shared/utils/calendar.ts");

const LEGACY = "legacy/src/attendance/attendance-shared.ts";
const STATUSES = ["present", "absent", "late", "leave"];
const IDS = ["s1", "s2", "s3", "s4", "s5", "s6"];

const status = (r: Rng): unknown =>
  r.chance(0.92)
    ? r.pick(STATUSES)
    : r.pick([null, "Present", "half-day", "", 3, true, undefined, [], {}]);
const note = (r: Rng): unknown =>
  r.chance(0.5)
    ? undefined
    : r.pick(["", "  late   bus ", "x".repeat(200), "y".repeat(201), "a\u00a0b", null, "{braced}"]);

const entry = (r: Rng, at: number): unknown => {
  if (r.chance(0.03)) return r.pick([null, 5, "x", [], {}]);
  const e: Record<string, unknown> = {};
  if (r.chance(0.95)) e.studentId = r.chance(0.95) ? IDS[at % 6] : r.pick(["", 7, null]);
  if (r.chance(0.97)) e.status = status(r);
  const n = note(r);
  if (n !== undefined) e.note = n;
  return e;
};

const rawMarks = (r: Rng): unknown => {
  if (r.chance(0.06)) return r.pick([undefined, null, [], "x", {}, 5]);
  return Array.from({ length: r.int(1, 6) }, (_, at) => entry(r, at));
};

const run = <T>(f: () => T): { ok: T } | { err: string } => {
  try {
    return { ok: JSON.parse(JSON.stringify(f() ?? null)) };
  } catch (e) {
    return { err: (e as Error).message };
  }
};

const listOf = (entries: Map<string, { status: unknown; note: string }>) =>
  [...entries].map(([id, m]) => [id, m.status, m.note]);

writeFixture(
  "attendance_marks",
  LEGACY,
  (r) => {
    const op = r.pick(["parse", "diff", "options", "describe"]);
    if (op === "parse") return { op, raw: rawMarks(r), max: r.pick([3, 5, 500]) };
    if (op === "options") {
      const body: Record<string, unknown> = {};
      if (r.chance(0.6)) body.revision = r.pick([0, 1, 7, "3", null]);
      if (r.chance(0.6))
        body.batchId = r.pick([
          "",
          "b".repeat(64),
          "b".repeat(70),
          "batch-1",
          5,
          null,
          "😀".repeat(40),
        ]);
      if (r.chance(0.6)) body.reason = r.pick(["", " sick ", "x".repeat(250), "a  b\n c", null]);
      return { op, body };
    }
    if (op === "describe") {
      return {
        op,
        lesson: r.pick(["Maths", "P1 {x}", "Art & Craft"]),
        date: "2026-01-05",
        from: r.pick([null, ...STATUSES]),
        to: r.pick([null, ...STATUSES]),
      };
    }
    const entries = Array.from({ length: r.int(1, 6) }, () => ({
      studentId: r.pick(IDS),
      status: r.pick([null, ...STATUSES]),
      note: r.pick(["", "late bus", "sick"]),
    }));
    const was = IDS.filter(() => r.chance(0.5)).map((id) => ({
      studentId: id,
      status: r.pick([null, ...STATUSES]),
      note: r.pick(["", "late bus", "sick"]),
    }));
    return { op, entries, was };
  },
  (i) => {
    if (i.op === "parse") {
      return run(() => listOf(parseMarks(i.raw, i.max as number) as never));
    }
    if (i.op === "options") return run(() => saveOptionsOf(i.body as never));
    if (i.op === "describe") {
      return run(() =>
        describeChange(i.lesson as string, i.date as string, i.from as never, i.to as never),
      );
    }
    const entries = new Map<string, { status: never; note: string }>();
    for (const e of i.entries as { studentId: string; status: never; note: string }[]) {
      entries.set(e.studentId, { status: e.status, note: e.note });
    }
    const was = new Map(
      (i.was as { studentId: string; status: never; note: string }[]).map((w) => [
        w.studentId,
        { status: w.status, note: w.note },
      ]),
    );
    return run(() => ({
      diff: diffMarks(entries as never, was as never),
      split: splitMarks(entries as never),
    }));
  },
);

const DATES = [
  "2026-11-06",
  "2026-11-07",
  "2026-11-14",
  "2026-11-21",
  "2026-11-28",
  "2026-11-29",
  "2026-12-05",
  "2026-12-19",
  "2024-02-29",
  "2026-11-01",
];
const WEEK = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
writeFixture(
  "attendance_rules",
  "legacy/src/attendance/status.ts",
  (r) => {
    const op = r.pick(["percent", "status", "workingDay"]);
    if (op === "percent") {
      const n = () => (r.chance(0.3) ? 0 : r.int(0, 40));
      return { op, counts: { present: n(), late: n(), absent: n(), leave: n() } };
    }
    if (op === "status") {
      return { op, value: r.pick([...STATUSES, "Present", "", " late", "half-day", "leave "]) };
    }
    const week = r.chance(0.15) ? [] : WEEK.filter(() => r.chance(0.75));
    return {
      op,
      date: r.pick(DATES),
      week,
      rule: r.pick(["none", "second", "first-third", "second-fourth", "weird"]),
    };
  },
  (i) => {
    if (i.op === "percent") return { ok: attendancePercent(i.counts as never) };
    if (i.op === "status") {
      const parsed = parseStatus(i.value);
      return { ok: [parsed ?? null, parsed ? statusLabel(parsed) : null] };
    }
    return {
      ok: isWorkingDay(i.date as string, {
        workingWeek: i.week as never,
        saturdayOff: i.rule as string,
      }),
    };
  },
);
