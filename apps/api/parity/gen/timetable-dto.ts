// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/timetable-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/timetable/dto/timetable.dto.ts");

const pipe = requestValidation();
const BODIES = {
  period: dto.PeriodBody,
  generate: dto.GenerateDayBody,
  subject: dto.SubjectBody,
  slotPlace: dto.SlotPlaceBody,
  slot: dto.SlotBody,
  coverPlace: dto.CoverPlaceBody,
  cover: dto.CoverBody,
} as const;
const QUERIES = {
  grid: dto.GridQueryDto,
  slotQuery: dto.SlotQueryDto,
  coverQuery: dto.CoverQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const text =
  (max: number) =>
  (r: Rng): unknown =>
    r.pick([
      "",
      " ",
      "Period 1",
      "  padded  ",
      "x".repeat(max),
      "x".repeat(max + 1),
      "😀".repeat(max),
      "😀".repeat(max + 1),
      "a\u00a0b",
    ]);
const id = (r: Rng): unknown =>
  r.pick([ID, "class-1", "", "x".repeat(64), "x".repeat(65), ID.toUpperCase()]);
const day = (r: Rng): unknown =>
  r.pick(["mon", "sun", "Monday", "", "x".repeat(10), "x".repeat(11)]);
const time = (r: Rng): unknown =>
  r.pick(["08:30", "8:30", "24:00", "", "x".repeat(10), "x".repeat(11), " 09:00 "]);
const date = (r: Rng): unknown =>
  r.pick([
    "2026-11-06",
    "2026-1-06",
    "2026-13-45",
    "",
    " 2026-11-06",
    "2026-11-06\n",
    "2026-11-06T10:00",
    "20261106",
  ]);
const numberLike = (r: Rng): unknown =>
  r.pick([
    "45",
    " 45 ",
    "4,5",
    "45.5",
    "1234567890123",
    "12345678901.12345",
    "abc",
    "",
    " ",
    "-3",
    "1e2",
    45,
    4.5,
    0,
    -1,
    Number.MAX_SAFE_INTEGER,
    null,
    true,
    [],
    {},
    "٣",
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const bool = (r: Rng): unknown => r.pick([true, false, "true", 1, 0, null, "yes"]);
const names = (r: Rng): unknown =>
  r.pick([
    "Maths, English;\nScience",
    ["Maths", "English"],
    "",
    [],
    ["a", 5],
    ["x".repeat(401)],
    "x".repeat(4000),
    "x".repeat(4001),
    Array.from({ length: 500 }, () => "a"),
    Array.from({ length: 501 }, () => "a"),
    5,
    null,
  ]);
const reason = (r: Rng): unknown =>
  r.pick(["", "Sick", "x".repeat(120), "x".repeat(121), "  spaced  ", 7]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  name: (r) => (r.chance(0.5) ? text(40)(r) : text(60)(r)),
  isBreak: bool,
  startTime: time,
  endTime: time,
  start: time,
  lessonMinutes: numberLike,
  lessons: numberLike,
  breakAfter: numberLike,
  breakMinutes: numberLike,
  dryRun: bool,
  names,
  code: text(12),
  classId: id,
  sectionId: id,
  day,
  periodId: id,
  subjectId: id,
  teacherId: id,
  room: text(30),
  substituteId: id,
  reason,
  date,
  first: (r) => r.pick(["1", "", "x".repeat(20), "x".repeat(21)]),
  unknown: text(10),
};
const OF: Record<Name, readonly string[]> = {
  period: ["name", "isBreak", "startTime", "endTime", "unknown"],
  generate: [
    "start",
    "lessonMinutes",
    "lessons",
    "breakAfter",
    "breakMinutes",
    "dryRun",
    "unknown",
  ],
  subject: ["names", "name", "code", "unknown"],
  slotPlace: ["classId", "sectionId", "day", "periodId", "unknown"],
  slot: ["classId", "sectionId", "day", "periodId", "subjectId", "teacherId", "room", "unknown"],
  coverPlace: ["classId", "sectionId", "periodId", "date", "unknown"],
  cover: ["classId", "sectionId", "periodId", "date", "substituteId", "reason", "unknown"],
  grid: ["classId", "sectionId", "first", "unknown"],
  slotQuery: ["classId", "sectionId", "day", "periodId", "unknown"],
  coverQuery: ["date", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "timetable_dto",
  "legacy/src/timetable/dto/timetable.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.6)) continue;
      const make = FIELDS[key] ?? text(10);
      // A query string holds text only.
      body[key] = isQuery ? String(make(r) ?? "") : r.chance(0.12) ? odd(r) : make(r);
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
