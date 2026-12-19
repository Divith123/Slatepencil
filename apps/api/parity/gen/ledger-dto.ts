// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/ledger-dto.ts`):
// the request classes are decorated, and tsx reads the decorator settings from that tsconfig.
//
// The ledger is new: the legacy API has no ledger routes, so there is no legacy DTO to import. The
// classes below declare the ledger's fields with the legacy decorators (`Trim`, `IsIsoDate` and
// `BlankIsAbsent` are the real ones from `shared/decorators`) and run them through the real legacy
// validation pipe. The fixture therefore proves that the Rust pipe (`http::pipe`) judges these
// declarations exactly as the legacy pipe judges the same decorators: which field is judged first,
// which sentence a failure gives, what a value looks like after `@Trim` and `@Type(() => Number)`.
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
// `class-validator` and `class-transformer` live in parity/legacy's node_modules. Resolve them from there
// the way the legacy code does, so the decorators below register with the same copy the pipe reads.
const api = resolve(dirname(fileURLToPath(import.meta.url)), "../legacy/src");
const fromLegacy = createRequire(resolve(api, "index.js"));
const legacyModule = (name: string) => import(pathToFileURL(fromLegacy.resolve(name)).href);
const { Type } = (await legacyModule("class-transformer")) as typeof import("class-transformer");
const { IsIn, IsInt, IsNotEmpty, IsOptional, IsString, Matches, Max, MaxLength, Min } =
  (await legacyModule("class-validator")) as typeof import("class-validator");
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { BlankIsAbsent, IsIsoDate, Trim } =
  await import("../legacy/src/shared/decorators/validation.decorators.ts");

const KINDS = ["asset", "liability", "equity", "income", "expense"] as const;
const CODE_SAID = "Give the account a code.";
const NAME_SAID = "Give the account a name.";
const CURRENCY_SAID = "A currency is three capital letters, like USD.";
const WHY_SAID = "Say why the entry is being corrected.";

class LedgerAccountBody {
  @MaxLength(32, { message: "Keep the code under 32 characters." })
  @IsString({ message: CODE_SAID })
  @IsNotEmpty({ message: CODE_SAID })
  @Trim()
  code!: string;

  @MaxLength(120, { message: "Keep the name under 120 characters." })
  @IsString({ message: NAME_SAID })
  @IsNotEmpty({ message: NAME_SAID })
  @Trim()
  name!: string;

  @IsIn(KINDS, { message: "Choose asset, liability, equity, income or expense." })
  @IsNotEmpty({ message: "Choose what the account stands for." })
  kind!: string;

  @IsOptional()
  @BlankIsAbsent()
  @Trim()
  @Matches(/^[A-Z]{3}$/, { message: CURRENCY_SAID })
  currency?: string;
}

class LedgerJournalQuery {
  @IsOptional()
  @Type(() => Number)
  @IsInt({ message: "afterSeq must be a whole number." })
  @Min(0, { message: "afterSeq cannot be negative." })
  afterSeq?: number;

  @IsOptional()
  @IsIsoDate("Choose a start date written as YYYY-MM-DD.")
  from?: string;

  @IsOptional()
  @IsIsoDate("Choose an end date written as YYYY-MM-DD.")
  to?: string;

  @IsOptional()
  @IsString()
  @Trim()
  @MaxLength(64, { message: "Keep the document kind under 64 characters." })
  sourceType?: string;

  @IsOptional()
  @IsString()
  @Trim()
  @MaxLength(128, { message: "Keep the document id under 128 characters." })
  sourceId?: string;

  @IsOptional()
  @Type(() => Number)
  @IsInt({ message: "The page size must be a whole number." })
  @Min(1)
  @Max(200)
  limit?: number;
}

class LedgerTrialQuery {
  @IsOptional()
  @IsIsoDate("Choose the day written as YYYY-MM-DD.")
  asOf?: string;
}

class LedgerReversalBody {
  @Matches(/^[\s\S]{3,}$/u, { message: WHY_SAID })
  @MaxLength(200, { message: "Keep the reason under 200 characters." })
  @IsString({ message: WHY_SAID })
  @IsNotEmpty({ message: WHY_SAID })
  @Trim()
  reason!: string;

  @IsOptional()
  @IsIsoDate("Choose the day the correction belongs to, written as YYYY-MM-DD.")
  ledgerDate?: string;
}

const pipe = requestValidation();
const BODIES = { account: LedgerAccountBody, reversal: LedgerReversalBody } as const;
const QUERIES = { journalQuery: LedgerJournalQuery, trialQuery: LedgerTrialQuery } as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Fees  ",
    "1000",
    "6100",
    "6 100",
    "a",
    "ab",
    "abc",
    "  ab  ",
    "x".repeat(31),
    "x".repeat(32),
    "x".repeat(33),
    "x".repeat(64),
    "x".repeat(65),
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(128),
    "x".repeat(129),
    "x".repeat(200),
    "x".repeat(201),
    "😀".repeat(32),
    "😀".repeat(33),
    "日本語",
    "a\u00a0b",
    "\u2028x\u2028",
    "fee.payment",
    "asset",
    "liability",
    "equity",
    "income",
    "expense",
    "Asset",
    "money",
    "USD",
    "usd",
    "US",
    "USDX",
    "  USD  ",
    "us$",
  ]);
const days = (r: Rng): string =>
  r.pick([
    "2026-04-01",
    "2026-12-31",
    "2026-02-30",
    "2026-13-45",
    "0000-00-00",
    "2026-5-1",
    "20260401",
    "",
    " ",
    " 2026-04-01",
    "2026-04-01 ",
    "2026-04-01\n",
    "tomorrow",
    "2026/04/01",
    "２０２６-04-01",
  ]);
const numbers = (r: Rng): unknown =>
  r.pick([
    "0",
    "1",
    "2",
    "50",
    "199",
    "200",
    "201",
    "-1",
    "1.5",
    "abc",
    "",
    " ",
    " 7 ",
    "1e2",
    "0x10",
    "Infinity",
    "9007199254740993",
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);

const OF: Record<Dto, readonly string[]> = {
  account: ["code", "name", "kind", "currency", "unknown"],
  reversal: ["reason", "ledgerDate", "unknown"],
  journalQuery: ["afterSeq", "from", "to", "sourceType", "sourceId", "limit", "unknown"],
  trialQuery: ["asOf", "unknown"],
};
const DAYS = new Set(["from", "to", "asOf", "ledgerDate"]);
const NUMBERS = new Set(["afterSeq", "limit"]);

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

// Valid values are favoured so a body gets past its first field often enough to test the rest.
const GOOD: Record<string, readonly unknown[]> = {
  code: ["6100", "  6100  ", "AB-1", "x".repeat(32), "Printing.2026", "a:b_c"],
  name: ["Printing", "  Printing  ", "x".repeat(120), "日本語", "Printing & post"],
  kind: KINDS,
  currency: ["USD", "  USD  ", "", "EUR"],
  reason: ["Wrong year", "  Wrong year  ", "abc", "日本語", "x".repeat(200)],
  ledgerDate: ["2026-04-01", "2026-12-31"],
  from: ["2026-04-01", "2026-12-31"],
  to: ["2026-04-01", "2026-12-31"],
  asOf: ["2026-04-01", "2026-12-31", "2026-02-30"],
  afterSeq: ["0", "1", "250", " 7 "],
  limit: ["1", "50", "200", " 7 "],
  sourceType: ["fee.payment", "  payroll.run  ", "x".repeat(64)],
  sourceId: ["3f2c1a9e-0000-4000-8000-000000000001", "x".repeat(128), "x".repeat(129)],
};
const REQUIRED = new Set(["code", "name", "kind", "reason"]);

await writeFixtureAsync(
  "ledger_dto",
  "legacy/src/shared/pipes/validation.pipe.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(REQUIRED.has(key) ? 0.93 : 0.6)) continue;
      if (key in GOOD && r.chance(0.6)) {
        body[key] = r.pick(GOOD[key] as unknown[]);
      } else if (DAYS.has(key)) body[key] = r.chance(0.12) && !isQuery ? odd(r) : days(r);
      else if (NUMBERS.has(key)) body[key] = numbers(r);
      else if (key === "kind")
        body[key] =
          r.chance(0.15) && !isQuery
            ? odd(r)
            : r.pick(["asset", "income", "expense", "Asset", "money", ""]);
      else body[key] = r.chance(0.15) && !isQuery ? odd(r) : texts(r);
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
  900,
);
