// Run with parity/legacy as the working directory (`pnpm --filter api run parity:gen` does): the legacy request classes
// are decorated, and tsx reads the decorator settings from the working directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { IdDto } = await import("../legacy/src/shared/dto/shared.dto.ts");
const { BookBody, BooksQueryDto, BorrowersQueryDto, IssueLoanDto, LibraryRulesDto, LoansQueryDto } =
  await import("../legacy/src/library/dto/library.dto.ts");

const pipe = requestValidation();
const BODIES = { book: BookBody, issue: IssueLoanDto, rules: LibraryRulesDto, id: IdDto } as const;
const QUERIES = {
  books: BooksQueryDto,
  loans: LoansQueryDto,
  borrowers: BorrowersQueryDto,
} as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Gitanjali  ",
    "The Hobbit",
    "a\u00a0b",
    "\u2028x\u2028",
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(80),
    "x".repeat(81),
    ` ${"x".repeat(80)} `,
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(200),
    "x".repeat(201),
    "😀".repeat(80),
    "😀".repeat(81),
    "❤\ufe0f".repeat(80),
    "fiction",
    "non-fiction",
    "reference",
    "Fiction",
    "issued",
    "overdue",
    "returned",
    "student",
    "staff",
    UUID,
    UUID.toUpperCase(),
    "3f2c1a9e-0000-4000-8000-00000000000",
    "not-a-uuid",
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
    7,
    10,
    11,
    50,
    51,
    180,
    181,
    9999,
    10000,
    1_000_000,
    1_000_001,
    "0x10",
    " 7 ",
    "1_0",
    "Infinity",
    2 ** 40,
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

// Valid values are favoured so a body gets past its first field often enough to test the rest.
const uuids = (r: Rng): unknown => (r.chance(0.7) ? UUID : texts(r));
const within = (low: number, high: number) => (r: Rng) =>
  r.chance(0.6) ? r.pick([low, high, String(low), ` ${high} `]) : numbers(r);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  title: (r) => (r.chance(0.5) ? r.pick(["The Hobbit", "  Gitanjali  ", "a\n\tb"]) : texts(r)),
  author: texts,
  isbn: texts,
  category: texts,
  copiesTotal: numbers,
  bookId: uuids,
  studentId: uuids,
  staffId: uuids,
  loanDays: within(1, 180),
  finePerDay: within(0, 1_000_000),
  maxLoans: within(1, 50),
  maxRenewals: within(0, 10),
  id: uuids,
  unknown: texts,
};
const OF: Record<Dto, readonly string[]> = {
  book: ["title", "author", "isbn", "category", "copiesTotal", "unknown"],
  issue: ["bookId", "studentId", "staffId", "unknown"],
  rules: ["loanDays", "finePerDay", "maxLoans", "maxRenewals", "unknown"],
  id: ["id", "unknown"],
  books: ["q", "limit", "offset", "category", "unknown"],
  loans: ["q", "limit", "offset", "status", "bookId", "studentId", "staffId", "unknown"],
  borrowers: ["kind", "q", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "library_dto",
  "legacy/src/library/dto/library.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(0.55)) continue;
      if (isQuery) {
        // A query string holds text only.
        body[key] = key === "limit" || key === "offset" ? pageText(r) : texts(r);
      } else {
        const make = FIELDS[key] ?? texts;
        body[key] = r.chance(0.15) ? odd(r) : make(r);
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
  900,
);
