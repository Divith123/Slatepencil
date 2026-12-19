// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/attendance-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/attendance/dto/attendance.dto.ts");

const pipe = requestValidation();
const BODIES = { register: dto.RegisterBody, periodRegister: dto.PeriodRegisterBody } as const;
const QUERIES = {
  registerQuery: dto.RegisterQueryDto,
  periodRegisterQuery: dto.PeriodRegisterQueryDto,
  dateQuery: dto.DateQueryDto,
  postingQuery: dto.PostingQueryDto,
  historyQuery: dto.HistoryQueryDto,
  reportQuery: dto.AttendanceReportQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const text =
  (max: number) =>
  (r: Rng): unknown =>
    r.pick([
      "",
      " ",
      "Sick",
      "  padded  ",
      "x".repeat(max),
      "x".repeat(max + 1),
      "😀".repeat(max),
      "😀".repeat(max + 1),
      "a\u00a0b",
    ]);
const id = (r: Rng): unknown =>
  r.pick(["class-1", "3f2c1a9e-0000-4000-8000-000000000001", "", "x".repeat(64), "x".repeat(65)]);
const date = (r: Rng): unknown =>
  r.pick([
    "2026-11-06",
    "2026-1-06",
    "2026-13-45",
    "",
    " 2026-11-06",
    "2026-11-06\n",
    "20261106",
    "2026-11-06".repeat(5),
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);

const entry = (r: Rng): unknown => {
  if (r.chance(0.08)) return r.pick([null, 5, "x", [], {}]);
  const e: Record<string, unknown> = {};
  if (r.chance(0.9))
    e.studentId = r.chance(0.8)
      ? r.pick(["s1", "s2", "s3"])
      : r.pick(["", "x".repeat(64), "x".repeat(65), 7, null]);
  if (r.chance(0.9)) {
    e.status = r.chance(0.7)
      ? r.pick(["present", "absent", "late", "leave", null])
      : r.pick(["Present", "x".repeat(20), "x".repeat(21), 3, "", true]);
  }
  if (r.chance(0.5))
    e.note = r.pick(["", " late ", "x".repeat(200), "x".repeat(201), 5, null, "  spaced  "]);
  if (r.chance(0.1)) e.extra = "dropped";
  return e;
};
const entries = (r: Rng): unknown => {
  if (r.chance(0.15))
    return r.pick([
      null,
      "x",
      5,
      {},
      [],
      Array.from({ length: 501 }, () => ({ studentId: "s", status: null })),
    ]);
  return Array.from({ length: r.int(1, 4) }, () => entry(r));
};
const revision = (r: Rng): unknown =>
  r.pick([0, 1, 7, -1, 2.5, "3", " 3 ", "abc", "", null, true, [], {}, 1e21]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  date: (r) => (r.chance(0.5) ? date(r) : text(40)(r)),
  classId: id,
  sectionId: (r) => (r.chance(0.2) ? "" : id(r)),
  entryId: id,
  entries,
  revision,
  batchId: text(64),
  reason: text(200),
  from: date,
  to: date,
  days: (r) => r.pick(["7", "31", "", "abc", "100", "999"]),
  below: text(10),
  sort: text(40),
  limit: (r) => r.pick(["", "0", "1", "25", "200", "201", "-1", "2.5", "abc", "1e2"]),
  offset: (r) => r.pick(["", "0", "5", "-1", "x", "Infinity"]),
  q: text(80),
  unknown: text(10),
};
const OF: Record<Name, readonly string[]> = {
  register: ["date", "classId", "sectionId", "entries", "revision", "batchId", "reason", "unknown"],
  periodRegister: [
    "entryId",
    "date",
    "classId",
    "sectionId",
    "entries",
    "revision",
    "batchId",
    "reason",
    "unknown",
  ],
  registerQuery: ["classId", "sectionId", "date", "unknown"],
  periodRegisterQuery: ["entryId", "classId", "sectionId", "date", "unknown"],
  dateQuery: ["date", "unknown"],
  postingQuery: ["days", "unknown"],
  historyQuery: ["from", "to", "unknown"],
  reportQuery: ["classId", "from", "to", "below", "sort", "limit", "offset", "q", "unknown"],
};
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "attendance_dto",
  "legacy/src/attendance/dto/attendance.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.65)) continue;
      const make = FIELDS[key] ?? text(10);
      body[key] = isQuery ? String(make(r) ?? "") : r.chance(0.1) ? odd(r) : make(r);
    }
    return { dto: name, body };
  },
  async (input) => {
    const isQuery = input.dto in QUERIES;
    const metatype = isQuery
      ? QUERIES[input.dto as keyof typeof QUERIES]
      : BODIES[input.dto as keyof typeof BODIES];
    try {
      const value = await pipe.transform(input.body, {
        type: isQuery ? "query" : "body",
        metatype,
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  900,
);
