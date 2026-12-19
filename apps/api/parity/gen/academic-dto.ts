// Run with parity/legacy as the working directory (`pnpm --filter api run parity:gen` does): the legacy request classes
// are decorated, and tsx reads the decorator settings from the working directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { YearBody, PeriodBody, ReopenBody } =
  await import("../legacy/src/academic/dto/academic.dto.ts");

const pipe = requestValidation();
const CLASSES = { year: YearBody, period: PeriodBody, reopen: ReopenBody } as const;

const strings = (r: Rng): unknown =>
  r.pick([
    "",
    " ",
    "a",
    "Term 1",
    "2026",
    "2026-01-01",
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(60),
    "x".repeat(61),
    "x".repeat(400),
    "x".repeat(401),
    "😀".repeat(30),
    "😀".repeat(31),
    "none",
    "second",
    "term",
    "active",
    "mon",
  ]);
const odd = (r: Rng): unknown =>
  r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1], { a: 1 }]);
const days = (r: Rng): unknown => {
  const all = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
  return r.pick([
    [],
    ["mon"],
    all,
    [...all, "mon"],
    ["mon", "xyz"],
    ["mon", "mon"],
    [1],
    "mon",
    "xyz",
    null,
    5,
    {},
    Array.from({ length: 8 }, () => "mon"),
    Array.from({ length: 8 }, () => "xyz"),
    ["sat", "sun", "mon"],
  ]);
};
const sequences = (r: Rng): unknown =>
  r.pick([
    "3",
    "abc",
    3.5,
    true,
    "",
    null,
    [],
    "1e2",
    {},
    0,
    -4,
    "0x10",
    " 7 ",
    "1_0",
    false,
    2 ** 40,
    "٣",
  ]);

const FIELDS = {
  name: strings,
  startDate: strings,
  endDate: strings,
  saturdayOff: strings,
  workingWeek: days,
  type: strings,
  status: strings,
  sequence: sequences,
  reason: strings,
  unknown: strings,
} as const;
const OF = {
  year: ["name", "startDate", "endDate", "workingWeek", "saturdayOff", "unknown"],
  period: [
    "name",
    "startDate",
    "endDate",
    "workingWeek",
    "saturdayOff",
    "type",
    "sequence",
    "status",
    "unknown",
  ],
  reopen: ["reason", "unknown"],
} as const;

const wholeBodies: unknown[] = [null, undefined, [], [1], [{}], "x", 5, true, 0];

await writeFixtureAsync(
  "academic_dto",
  "legacy/src/academic/dto/academic.dto.ts",
  (r) => {
    const dto = r.pick(["year", "period", "reopen"] as const);
    if (r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(0.5)) continue;
      body[key] = r.chance(0.2) ? odd(r) : FIELDS[key as keyof typeof FIELDS](r);
    }
    return { dto, body };
  },
  async (input) => {
    try {
      const value = await pipe.transform(input.body, {
        type: "body",
        metatype: CLASSES[input.dto],
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  600,
);
