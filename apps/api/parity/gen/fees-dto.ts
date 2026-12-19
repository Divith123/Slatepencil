// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/fees-dto.ts`): the
// legacy request classes are decorated, and tsx reads the decorator settings from that tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { ChargeChanges, ChargeRunBody, ChargesBody, DuesQueryDto, FeeItemBody, FeeItemChanges } =
  await import("../legacy/src/fees/dto/fees.dto.ts");

const pipe = requestValidation();
const BODIES = {
  item: FeeItemBody,
  itemChanges: FeeItemChanges,
  run: ChargeRunBody,
  charges: ChargesBody,
  chargeChanges: ChargeChanges,
} as const;
const QUERIES = { dues: DuesQueryDto } as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const UUID2 = "3f2c1a9e-0000-4000-8000-000000000002";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Tuition  ",
    "Bus fee",
    "a\u00a0b",
    "\u2028x\u2028",
    "x".repeat(80),
    "x".repeat(81),
    ` ${"x".repeat(80)} `,
    "x".repeat(200),
    "x".repeat(201),
    "😀".repeat(80),
    "😀".repeat(81),
    "due",
    "overdue",
    "paid",
    "name",
    "balance",
    "Balance",
    "ab",
    UUID,
    UUID.toUpperCase(),
    "3f2c1a9e-0000-4000-8000-00000000000",
    "not-a-uuid",
    "none",
  ]);
const amounts = (r: Rng): unknown =>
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
    500,
    "500",
    150_000,
    1_000_000_000_000,
    1_000_000_000_001,
    "0x10",
    " 7 ",
    "Infinity",
    2 ** 40,
    0.5,
  ]);
const days = (r: Rng): unknown =>
  r.pick([
    "2026-05-01",
    "2026-5-1",
    "1999-12-31",
    "2101-01-01",
    "2026-02-30",
    "2026-13-45",
    "2026-05-01\n",
    " 2026-05-01",
    "20260501",
    "",
    null,
    5,
    true,
    {},
    [],
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const ids = (r: Rng): unknown => (r.chance(0.6) ? UUID : texts(r));
const idLists = (r: Rng): unknown =>
  r.pick([
    [],
    [UUID],
    [UUID, UUID2],
    [UUID, "nope"],
    [UUID, 5],
    UUID,
    "nope",
    "",
    null,
    5,
    {},
    Array.from({ length: 200 }, () => UUID),
    Array.from({ length: 201 }, () => UUID),
    Array.from({ length: 500 }, () => UUID),
    Array.from({ length: 501 }, () => UUID),
  ]);
const flags = (r: Rng): unknown => r.pick([true, false, "true", 1, 0, null, "", {}, []]);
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

const FIELDS: Record<string, (r: Rng) => unknown> = {
  name: (r) => (r.chance(0.5) ? r.pick(["Tuition", "  Bus  ", "a\n\tb"]) : texts(r)),
  amount: (r) => (r.chance(0.5) ? r.pick([500, "500", 150_000, 1]) : amounts(r)),
  dueDate: days,
  classId: (r) => (r.chance(0.5) ? r.pick([UUID, "", null]) : ids(r)),
  classIds: idLists,
  studentIds: idLists,
  discount: (r) => (r.chance(0.4) ? r.pick([0, 100, "100", null]) : amounts(r)),
  discountNote: texts,
  dryRun: flags,
  unknown: texts,
};
const OF: Record<Dto, readonly string[]> = {
  item: ["name", "amount", "dueDate", "classId", "classIds", "unknown"],
  itemChanges: ["name", "amount", "dueDate", "classId", "classIds", "unknown"],
  run: ["dryRun", "unknown"],
  charges: ["studentIds", "name", "amount", "dueDate", "discount", "discountNote", "unknown"],
  chargeChanges: ["name", "amount", "dueDate", "discount", "discountNote", "unknown"],
  dues: ["q", "limit", "offset", "classId", "status", "sort", "unknown"],
};
// A body that is mostly right gets past its first fields, so the later ones are tested too.
const GOOD: Record<string, unknown> = {
  name: "Tuition",
  amount: 5000,
  dueDate: "2026-05-01",
  studentIds: [UUID],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "fees_dto",
  "legacy/src/fees/dto/fees.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    const mostlyGood = !isQuery && r.chance(0.5);
    for (const key of OF[dto]) {
      if (mostlyGood && key in GOOD && !r.chance(0.2)) {
        body[key] = GOOD[key];
        continue;
      }
      if (!r.chance(0.55)) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : key === "status"
              ? r.pick(["due", "overdue", "paid", "", "x"])
              : key === "sort"
                ? r.pick(["name", "balance", "due", "", "x"])
                : texts(r);
      } else {
        const make = FIELDS[key] ?? texts;
        body[key] = r.chance(0.12) ? odd(r) : make(r);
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
  1200,
);
