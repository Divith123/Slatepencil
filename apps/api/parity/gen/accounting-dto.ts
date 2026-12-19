// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/accounting-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { AccountingPeriodQueryDto, JournalQueryDto } =
  await import("../legacy/src/accounting/dto/accounting.dto.ts");

const pipe = requestValidation();
const QUERIES = { period: AccountingPeriodQueryDto, journal: JournalQueryDto } as const;
type Dto = keyof typeof QUERIES;

const day = (r: Rng): string =>
  r.pick([
    "2026-04-01",
    "2026-12-31",
    "2026-5-1",
    "2026-02-30",
    "2026-13-45",
    "",
    " ",
    "2026-04-01\n",
    " 2026-04-01",
    "20260401",
    "abc",
  ]);
const pageText = (r: Rng): string =>
  r.pick(["", " ", "0", "1", "25", "200", "201", "-1", "2.5", "abc", "1e2", " 7 "]);
const OF: Record<Dto, readonly string[]> = {
  period: ["from", "to", "unknown"],
  journal: ["from", "to", "limit", "offset", "unknown"],
};

await writeFixtureAsync(
  "accounting_dto",
  "legacy/src/accounting/dto/accounting.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(0.6)) continue;
      body[key] = key === "limit" || key === "offset" ? pageText(r) : day(r);
    }
    return { dto, body };
  },
  async (input) => {
    try {
      const value = await pipe.transform(input.body, {
        type: "query",
        metatype: QUERIES[input.dto as Dto],
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  600,
);
