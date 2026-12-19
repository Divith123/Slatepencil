// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/curriculum-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/curriculum/dto/curriculum.dto.ts");

const pipe = requestValidation();
const BODIES = {
  syllabus: dto.SyllabusBody,
  draft: dto.DraftBody,
  coverage: dto.CoverageBody,
} as const;
const QUERIES = { query: dto.CurriculumQueryDto } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const text =
  (max: number) =>
  (r: Rng): unknown =>
    r.pick([
      "",
      " ",
      "Fractions",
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
const lessons = (r: Rng): unknown =>
  r.pick([0, 1, 200, 201, -1, 2.5, "3", " 3 ", "abc", "", null, true, [], {}, "1e2"]);

const topic = (r: Rng): unknown => {
  if (r.chance(0.06)) return r.pick([null, 5, "x", [], {}]);
  const t: Record<string, unknown> = {};
  if (r.chance(0.4)) t.lineage = r.chance(0.2) ? "" : uuid(r);
  if (r.chance(0.9)) t.title = r.chance(0.85) ? r.pick(["Fractions", " Decimals "]) : text(160)(r);
  if (r.chance(0.9)) t.outcomes = r.chance(0.85) ? r.pick(["", "Add", "a\nb"]) : text(2000)(r);
  if (r.chance(0.9)) t.plannedBy = r.chance(0.3) ? null : date(r);
  if (r.chance(0.9)) t.lessons = r.chance(0.7) ? r.int(0, 200) : lessons(r);
  return t;
};
const unit = (r: Rng): unknown => {
  if (r.chance(0.05)) return r.pick([null, 5, "x", [], {}]);
  const u: Record<string, unknown> = {};
  if (r.chance(0.9)) u.title = r.chance(0.85) ? r.pick(["Number", " Geometry "]) : text(120)(r);
  if (r.chance(0.9)) {
    u.topics = r.chance(0.1)
      ? r.pick([
          null,
          "x",
          5,
          {},
          Array.from({ length: 61 }, () => ({
            title: "t",
            outcomes: "",
            plannedBy: null,
            lessons: 1,
          })),
        ])
      : Array.from({ length: r.int(0, 3) }, () => topic(r));
  }
  return u;
};
const units = (r: Rng): unknown => {
  if (r.chance(0.12))
    return r.pick([
      null,
      "x",
      5,
      {},
      Array.from({ length: 41 }, () => ({ title: "u", topics: [] })),
    ]);
  return Array.from({ length: r.int(0, 3) }, () => unit(r));
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  yearId: (r) => (r.chance(0.3) ? "" : uuid(r)),
  classId: uuid,
  subjectId: uuid,
  units,
  note: (r) => (r.chance(0.5) ? text(500)(r) : text(300)(r)),
  lineage: uuid,
  sectionId: (r) => (r.chance(0.3) ? null : uuid(r)),
  covered: (r) => r.pick([true, false, "true", 1, null]),
  coveredOn: (r) => (r.chance(0.3) ? "" : date(r)),
  unknown: text(10),
};
const OF: Record<Name, readonly string[]> = {
  query: ["yearId", "unknown"],
  syllabus: ["classId", "subjectId", "yearId", "unknown"],
  draft: ["units", "note", "unknown"],
  coverage: ["lineage", "sectionId", "covered", "coveredOn", "note", "unknown"],
};
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "curriculum_dto",
  "legacy/src/curriculum/dto/curriculum.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(name === "draft" ? 0.85 : 0.7)) continue;
      const make = FIELDS[key] ?? text(10);
      body[key] = isQuery ? String(make(r) ?? "") : r.chance(0.08) ? odd(r) : make(r);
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
