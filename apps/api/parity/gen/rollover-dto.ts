// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/rollover-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { RolloverBody } = await import("../legacy/src/rollover/dto/rollover.dto.ts");

const pipe = requestValidation();

const id = (r: Rng): unknown =>
  r.pick([
    "c1",
    "c2",
    "3f2c1a9e-0000-4000-8000-000000000001",
    "",
    " ",
    "x".repeat(64),
    "x".repeat(65),
    5,
    null,
    true,
    {},
    [],
    ["a"],
  ]);
const section = (r: Rng): unknown =>
  r.pick(["s1", "s2", "", " ", "x".repeat(64), "x".repeat(65), 5, null, {}, []]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, "x", true, false, {}, [], ["a"], [1], [[]]]);
const kind = (r: Rng): unknown =>
  r.pick(["move", "repeat", "graduate", "move", "repeat", "graduate", "stay", "", null, 5, "Move"]);

const destination = (r: Rng): unknown => {
  if (r.chance(0.12)) return odd(r);
  const to: Record<string, unknown> = {};
  if (r.chance(0.9)) to.kind = kind(r);
  if (r.chance(0.7)) to.classId = r.chance(0.7) ? "c2" : id(r);
  if (r.chance(0.5)) to.sectionId = r.chance(0.7) ? "s2" : section(r);
  if (r.chance(0.1)) to.extra = "x";
  return to;
};
const move = (r: Rng): unknown => {
  if (r.chance(0.08)) return odd(r);
  const item: Record<string, unknown> = {};
  if (r.chance(0.92)) item.classId = r.chance(0.7) ? "c1" : id(r);
  if (r.chance(0.6)) item.sectionId = r.chance(0.7) ? "s1" : section(r);
  if (r.chance(0.95)) item.to = destination(r);
  if (r.chance(0.1)) item.extra = 1;
  return item;
};
const exception = (r: Rng): unknown => {
  if (r.chance(0.08)) return odd(r);
  const item: Record<string, unknown> = {};
  if (r.chance(0.92)) item.studentId = r.chance(0.7) ? "st1" : id(r);
  if (r.chance(0.92))
    item.action = r.pick(["repeat", "leave", "repeat", "leave", "x", "", null, 5]);
  return item;
};
const list = (r: Rng, make: (r: Rng) => unknown, size: number): unknown => {
  if (r.chance(0.07)) return odd(r);
  if (r.chance(0.02)) return Array.from({ length: size + 1 }, () => ({}));
  const items: unknown[] = Array.from({ length: r.int(0, 4) }, () => make(r));
  if (r.chance(0.05)) items.push([make(r), 5]);
  return items;
};

await writeFixtureAsync(
  "rollover_dto",
  "legacy/src/rollover/dto/rollover.dto.ts",
  (r) => {
    if (r.chance(0.04)) return { body: r.pick([null, undefined, [], [1], "x", 5, true]) };
    const body: Record<string, unknown> = {};
    if (r.chance(0.8)) body.toYearId = r.chance(0.7) ? "y2" : id(r);
    if (r.chance(0.92)) body.moves = list(r, move, 2000);
    if (r.chance(0.5)) body.exceptions = list(r, exception, 5000);
    if (r.chance(0.6))
      body.confirm = r.pick(["Next year", "", "x".repeat(80), "x".repeat(81), 5, null]);
    if (r.chance(0.1)) body.unknown = "x";
    return { body };
  },
  async (input) => {
    try {
      const value = await pipe.transform(input.body, { type: "body", metatype: RolloverBody });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  1500,
);
