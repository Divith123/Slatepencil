// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/scholarships-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { AwardBody, AwardQueryDto, DecisionBody, RevokeBody, SchemeBody, SchemeQueryDto } =
  await import("../legacy/src/scholarships/dto/scholarships.dto.ts");

const pipe = requestValidation();
const BODIES = {
  scheme: SchemeBody,
  award: AwardBody,
  decision: DecisionBody,
  revoke: RevokeBody,
} as const;
const QUERIES = { awards: AwardQueryDto, schemes: SchemeQueryDto } as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Merit  ",
    "Needs-based",
    "a\u00a0b",
    "x".repeat(80),
    "x".repeat(160),
    "x".repeat(161),
    "x".repeat(240),
    "x".repeat(241),
    "x".repeat(600),
    "x".repeat(601),
    "x".repeat(2000),
    "x".repeat(2001),
    "😀".repeat(80),
    "😀".repeat(81),
    "percent",
    "fixed",
    "approve",
    "reject",
    "pending",
    "approved",
    "rejected",
    "revoked",
    "open",
    "closed",
    "Open",
    UUID,
    UUID.toUpperCase(),
    "not-a-uuid",
    "2026-01-01",
  ]);
const numbers = (r: Rng): unknown =>
  r.pick([
    "3",
    "abc",
    3.5,
    "3.5",
    true,
    false,
    "",
    " ",
    null,
    [],
    [2],
    "1e2",
    {},
    0,
    "0",
    1,
    -1,
    5000,
    "5000",
    10_000,
    10_001,
    2 ** 40,
    1e20,
    "Infinity",
    " 7 ",
  ]);
const days = (r: Rng): unknown =>
  r.pick(["2026-04-01", "2026-12-31", "2026-5-1", "2026-02-30", "", null, 5, " 2026-04-01", {}]);
const names = (r: Rng): unknown =>
  r.pick([
    [],
    ["tuition"],
    ["  Tuition ", "tuition", "Bus"],
    ["x".repeat(160)],
    ["x".repeat(161)],
    [5],
    ["a", 5],
    "tuition",
    null,
    undefined,
    5,
    Array.from({ length: 20 }, (_, i) => `n${i}`),
    Array.from({ length: 21 }, (_, i) => `n${i}`),
    {},
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const ids = (r: Rng): unknown => (r.chance(0.6) ? UUID : texts(r));
const pageText = (r: Rng): string =>
  r.pick(["", " ", "0", "1", "25", "200", "201", "-1", "2.5", "abc", "1e2", " 7 "]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  name: (r) => (r.chance(0.5) ? r.pick(["Merit", "  Needs  "]) : texts(r)),
  description: texts,
  funder: texts,
  eligibility: texts,
  kind: (r) => (r.chance(0.6) ? r.pick(["percent", "fixed"]) : texts(r)),
  value: (r) => (r.chance(0.5) ? r.pick([5000, "5000", 100]) : numbers(r)),
  chargeNames: names,
  validFrom: days,
  validTo: days,
  budget: (r) => (r.chance(0.3) ? r.pick([null, undefined, 100_000]) : numbers(r)),
  seats: (r) => (r.chance(0.3) ? r.pick([null, undefined, 10]) : numbers(r)),
  schemeId: ids,
  studentId: ids,
  statement: texts,
  decision: (r) => (r.chance(0.6) ? r.pick(["approve", "reject"]) : texts(r)),
  note: texts,
  reason: texts,
  unknown: texts,
};
const OF: Record<Dto, readonly string[]> = {
  scheme: [
    "name",
    "description",
    "funder",
    "eligibility",
    "kind",
    "value",
    "chargeNames",
    "validFrom",
    "validTo",
    "budget",
    "seats",
    "unknown",
  ],
  award: ["schemeId", "studentId", "statement", "unknown"],
  decision: ["decision", "note", "unknown"],
  revoke: ["reason", "unknown"],
  awards: ["q", "limit", "offset", "status", "schemeId", "studentId", "unknown"],
  schemes: ["status", "unknown"],
};
const GOOD: Record<string, unknown> = {
  name: "Merit",
  description: "d",
  funder: "f",
  eligibility: "e",
  kind: "percent",
  value: 5000,
  chargeNames: ["tuition"],
  validFrom: "2026-04-01",
  validTo: "2026-12-31",
  schemeId: UUID,
  studentId: UUID,
  statement: "Top of the class",
  decision: "approve",
  note: "ok",
  reason: "moved away",
};
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "scholarships_dto",
  "legacy/src/scholarships/dto/scholarships.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    const mostlyGood = !isQuery && r.chance(0.6);
    for (const key of OF[dto]) {
      if (mostlyGood && key in GOOD && !r.chance(0.15)) {
        body[key] = GOOD[key];
        continue;
      }
      if (!r.chance(0.55)) continue;
      if (isQuery) {
        body[key] = key === "limit" || key === "offset" ? pageText(r) : texts(r);
      } else {
        const make = FIELDS[key] ?? texts;
        body[key] = r.chance(0.1) ? odd(r) : make(r);
      }
    }
    return { dto, body };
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
  1500,
);
