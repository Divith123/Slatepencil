// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/report-cards-dto.ts`): the
// legacy request classes are decorated, and tsx reads the decorator settings from the working directory.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/report-cards/dto/report-cards.dto.ts");

const pipe = requestValidation();
const BODIES = { release: dto.ReleaseBody, remarks: dto.RemarksBody } as const;
const QUERIES = {
  scope: dto.ScopeQueryDto,
  classScope: dto.ClassScopeQueryDto,
  overview: dto.OverviewQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "1",
    "Well done",
    "a\u00a0b",
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(64),
    "x".repeat(65),
    "x".repeat(600),
    "x".repeat(601),
    "😀".repeat(64),
    "😀".repeat(65),
    "😀".repeat(600),
    "😀".repeat(601),
    UUID,
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const ids = (r: Rng): unknown => (r.chance(0.7) ? UUID : texts(r));

const OF: Record<Name, readonly string[]> = {
  release: ["classId", "yearId", "termId", "unknown"],
  remarks: ["teacher", "principal", "unknown"],
  scope: ["yearId", "termId", "unknown"],
  classScope: ["classId", "yearId", "termId", "unknown"],
  overview: ["classId", "yearId", "termId", "first", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "report_cards_dto",
  "legacy/src/report-cards/dto/report-cards.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.7)) continue;
      const make = key.endsWith("Id") ? ids : texts;
      body[key] = !isQuery && r.chance(0.12) ? odd(r) : make(r);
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
