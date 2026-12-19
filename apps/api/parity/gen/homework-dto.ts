// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/homework-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/homework/dto/homework.dto.ts");

const pipe = requestValidation();
const BODIES = {
  body: dto.HomeworkBody,
  changes: dto.HomeworkChanges,
  marks: dto.HomeworkMarksBody,
} as const;
const QUERIES = { query: dto.HomeworkQueryDto } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const text =
  (max: number) =>
  (r: Rng): unknown =>
    r.pick([
      "",
      " ",
      "Chapter 3",
      "  padded  ",
      "x".repeat(max),
      "x".repeat(max + 1),
      "😀".repeat(max),
      "a\u00a0b",
    ]);
const uuid = (r: Rng): unknown =>
  r.pick([UUID, UUID.toUpperCase(), "not-a-uuid", "", "3f2c1a9e-0000-4000-8000-00000000000"]);
const date = (r: Rng): unknown =>
  r.pick(["2026-11-06", "2026-1-06", "2026-13-45", "", " 2026-11-06", "20261106"]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);

const mark = (r: Rng): unknown => {
  if (r.chance(0.08)) return r.pick([null, 5, "x", [], {}]);
  const e: Record<string, unknown> = {};
  if (r.chance(0.9))
    e.studentId = r.chance(0.8) ? r.pick(["s1", "s2"]) : r.pick(["", "x".repeat(65), 7, null]);
  if (r.chance(0.9)) {
    e.state = r.chance(0.8)
      ? r.pick(["assigned", "submitted", "returned", "excused"])
      : r.pick(["Assigned", "", 3, null]);
  }
  if (r.chance(0.5)) e.handedOn = r.chance(0.3) ? null : date(r);
  if (r.chance(0.4)) e.note = r.chance(0.2) ? null : text(2000)(r);
  if (r.chance(0.4)) e.feedback = r.chance(0.2) ? null : text(6000)(r);
  return e;
};
const marks = (r: Rng): unknown => {
  if (r.chance(0.15)) {
    return r.pick([
      null,
      "x",
      5,
      {},
      [],
      Array.from({ length: 501 }, () => ({ studentId: "s", state: "assigned" })),
    ]);
  }
  return Array.from({ length: r.int(1, 4) }, () => mark(r));
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  classId: uuid,
  subjectId: uuid,
  sectionId: (r) => (r.chance(0.3) ? null : uuid(r)),
  due: (r) => r.pick(["upcoming", "past", "", "later", "UPCOMING"]),
  title: text(120),
  instructions: text(6000),
  dueOn: date,
  marks,
  limit: (r) => r.pick(["", "0", "1", "25", "200", "201", "abc"]),
  offset: (r) => r.pick(["", "0", "5", "-1", "x"]),
  q: text(80),
  unknown: text(10),
};
const OF: Record<Name, readonly string[]> = {
  query: ["classId", "subjectId", "due", "limit", "offset", "q", "unknown"],
  body: ["classId", "sectionId", "subjectId", "title", "instructions", "dueOn", "unknown"],
  changes: ["title", "instructions", "dueOn", "unknown"],
  marks: ["marks", "unknown"],
};
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "homework_dto",
  "legacy/src/homework/dto/homework.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.7)) continue;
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
