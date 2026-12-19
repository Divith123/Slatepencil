// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/exams-dto.ts`): the
// legacy request classes are decorated, and tsx reads the decorator settings from the working directory.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/exams/dto/exams.dto.ts");

const pipe = requestValidation();
const BODIES = {
  exam: dto.ExamBody,
  changes: dto.ExamChanges,
  paper: dto.PaperBody,
  paperChanges: dto.PaperChanges,
  marks: dto.MarksBody,
} as const;
const QUERIES = { exams: dto.ExamsQueryDto, section: dto.SectionScopeQuery } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Term 1  ",
    "Midterm",
    "a\u00a0b",
    "\u2028x\u2028",
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(64),
    "x".repeat(65),
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(120),
    "x".repeat(121),
    "😀".repeat(64),
    "😀".repeat(65),
    "😀".repeat(120),
    "😀".repeat(121),
    "❤\ufe0f".repeat(64),
    "draft",
    "published",
    "current",
    "letter",
    "gpa4",
    "constructor",
    "-start",
    "name",
    UUID,
  ]);
const dates = (r: Rng): unknown =>
  r.pick([
    "2026-01-05",
    "2026-1-5",
    "05/01/2026",
    "",
    " ",
    "nope",
    "2026-02-30",
    "x".repeat(40),
    "x".repeat(41),
    null,
    5,
    true,
  ]);
const numbers = (r: Rng): unknown =>
  r.pick([
    100,
    "100",
    " 100 ",
    1,
    0,
    -1,
    1000,
    1001,
    2.5,
    "2.5",
    "2,5",
    "12.12345",
    "123456789012",
    "1234567890123",
    "abc",
    "",
    " ",
    "1e2",
    null,
    true,
    [],
    {},
    2 ** 40,
    "0x10",
    "1_0",
  ]);
const ids = (r: Rng): unknown =>
  r.pick([
    [UUID],
    [UUID, UUID],
    [],
    ["a", "b"],
    [1],
    [UUID, 2],
    UUID,
    "x",
    5,
    null,
    {},
    Array.from({ length: 100 }, () => UUID),
    Array.from({ length: 101 }, () => UUID),
    Array.from({ length: 200 }, () => "c"),
    Array.from({ length: 201 }, () => "c"),
  ]);
const value = (r: Rng): unknown =>
  r.pick([
    "7",
    "7.5",
    "A",
    "absent",
    "",
    " ",
    null,
    7,
    7.5,
    0,
    -1,
    "x".repeat(40),
    "x".repeat(41),
    "😀".repeat(20),
    "😀".repeat(21),
    true,
    {},
    [],
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const pageText = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "0",
    "1",
    "25",
    "200",
    "201",
    "-1",
    "2.5",
    "abc",
    "1e2",
    "0x10",
    " 7 ",
    "Infinity",
  ]);

const entry = (r: Rng): unknown => {
  if (r.chance(0.08)) return r.pick([null, 5, "x", [], [1], true]);
  const e: Record<string, unknown> = {};
  if (r.chance(0.85)) e.paperId = r.chance(0.7) ? UUID : texts(r);
  if (r.chance(0.85)) e.studentId = r.chance(0.7) ? UUID : texts(r);
  if (r.chance(0.7)) e.value = value(r);
  if (r.chance(0.1)) e.extra = 1;
  return e;
};
const entries = (r: Rng): unknown => {
  if (r.chance(0.15)) return r.pick([null, "x", 5, {}, [], true]);
  return Array.from({ length: r.pick([1, 1, 2, 3, 5, 1000, 1001]) }, () => entry(r));
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  name: texts,
  classIds: ids,
  startDate: dates,
  endDate: dates,
  maxMarks: numbers,
  passMarks: numbers,
  examDate: dates,
  gradeScale: texts,
  subjectIds: ids,
  subjectId: (r) => (r.chance(0.7) ? UUID : texts(r)),
  entries,
  unknown: texts,
};
const OF: Record<Name, readonly string[]> = {
  exam: [
    "name",
    "classIds",
    "startDate",
    "endDate",
    "maxMarks",
    "gradeScale",
    "subjectIds",
    "unknown",
  ],
  changes: ["name", "startDate", "endDate", "gradeScale", "unknown"],
  paper: ["subjectId", "maxMarks", "passMarks", "examDate", "unknown"],
  paperChanges: ["maxMarks", "passMarks", "examDate", "unknown"],
  marks: ["entries", "unknown"],
  exams: ["q", "limit", "offset", "classId", "yearId", "status", "sort", "unknown"],
  section: ["sectionId", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "exams_dto",
  "legacy/src/exams/dto/exams.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(name === "marks" ? 0.9 : 0.6)) continue;
      if (isQuery) {
        body[key] = key === "limit" || key === "offset" ? pageText(r) : texts(r);
      } else {
        const make = FIELDS[key] ?? texts;
        body[key] = r.chance(0.12) ? odd(r) : make(r);
      }
    }
    return { dto: name, body };
  },
  async (input) => {
    const isQuery = input.dto in QUERIES;
    const metatype = isQuery
      ? QUERIES[input.dto as keyof typeof QUERIES]
      : BODIES[input.dto as keyof typeof BODIES];
    try {
      const kept = await pipe.transform(input.body, {
        type: isQuery ? "query" : "body",
        metatype,
      });
      return { ok: JSON.parse(JSON.stringify(kept ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  900,
);
