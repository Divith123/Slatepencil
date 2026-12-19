// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/canteen-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from the working
// directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const counter = await import("../legacy/src/canteen/dto/canteen.dto.ts");
const menus = await import("../legacy/src/canteen/dto/menus.dto.ts");

const pipe = requestValidation();
const BODIES = {
  order: counter.OrderBody,
  topup: counter.TopupBody,
  refund: counter.RefundBody,
  adjust: counter.AdjustBody,
  limit: counter.LimitBody,
  item: menus.ItemBody,
  plan: menus.PlanBody,
  enrol: menus.EnrolBody,
  diet: menus.DietBody,
} as const;
const QUERIES = {
  lookup: counter.LookupQueryDto,
  orders: counter.OrdersQueryDto,
  wallets: counter.WalletsQueryDto,
  ledger: counter.LedgerQueryDto,
  log: counter.LogQueryDto,
  day: counter.DayQueryDto,
  items: menus.ItemsQueryDto,
  enrolments: menus.EnrolmentsQueryDto,
  diets: menus.DietsQueryDto,
} as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Dal rice  ",
    "Tea",
    "a\u00a0b",
    "x".repeat(60),
    "x".repeat(61),
    "x".repeat(64),
    "x".repeat(65),
    "x".repeat(80),
    "x".repeat(81),
    ` ${"x".repeat(80)} `,
    "x".repeat(200),
    "x".repeat(201),
    "x".repeat(300),
    "x".repeat(301),
    "😀".repeat(80),
    "😀".repeat(81),
    "cash",
    "bank-transfer",
    "Cash",
    "lunch",
    "dinner",
    "paid",
    "refunded",
    "true",
    "false",
    "topup",
    "sale.blocked",
    "upcoming",
    "running",
    UUID,
    UUID.toUpperCase(),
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
    2,
    7,
    20,
    21,
    127,
    128,
    100_000,
    100_001,
    99_999_999,
    100_000_000,
    100_000_001,
    -100_000_000,
    -100_000_001,
    "Infinity",
    "-Infinity",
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
const DAYS = [
  "2026-11-06",
  "2026-13-01",
  "2026-02-30",
  "26-11-06",
  "2026-1-06",
  "",
  " 2026-11-06",
  "2026-11-06\n",
  "abc",
  "2026-11-06T10:00",
];
const day = (r: Rng): unknown =>
  r.chance(0.6) ? "2026-11-06" : r.chance(0.7) ? r.pick(DAYS) : odd(r);

const uuids = (r: Rng): unknown => (r.chance(0.7) ? UUID : r.chance(0.8) ? texts(r) : odd(r));
const within = (low: number, high: number) => (r: Rng) =>
  r.chance(0.6) ? r.pick([low, high, String(low), ` ${high} `, (low + high) >> 1]) : numbers(r);
const bool = (r: Rng): unknown => (r.chance(0.7) ? r.chance(0.5) : odd(r));

const listOf =
  (pool: readonly string[], max: number) =>
  (r: Rng): unknown => {
    const k = r.int(0, 9);
    if (k <= 3) return Array.from({ length: r.int(0, 3) }, () => r.pick(pool));
    if (k === 4) return [r.pick(pool), "nonsense"];
    if (k === 5) return r.pick(pool);
    if (k === 6) return Array.from({ length: max + 1 }, () => r.pick(pool));
    if (k === 7) return [r.pick(pool), 5];
    if (k === 8) return r.pick([null, "", "nonsense", 5, {}]);
    return Array.from({ length: max }, () => r.pick(pool));
  };
const ALLERGENS = [
  "peanuts",
  "tree_nuts",
  "milk",
  "eggs",
  "gluten",
  "soy",
  "fish",
  "shellfish",
  "sesame",
  "mustard",
];
const DIETS = ["vegetarian", "vegan", "jain", "halal", "no_pork", "no_beef"];

const lineOf = (r: Rng): unknown => {
  const k = r.int(0, 11);
  if (k <= 3) return { itemId: UUID, qty: r.pick([1, 2, 20, "3", " 4 "]) };
  if (k === 6) return { itemId: UUID, qty: r.pick([0, 21, -1, 2.5, "abc", null, true, [], {}]) };
  if (k === 7) return { itemId: r.pick(["bad", "", 5, null, UUID.toUpperCase()]), qty: 1 };
  if (k === 8) return { itemId: UUID };
  if (k === 9) return { qty: 2 };
  if (k >= 10) return r.pick([null, 5, "x", true, [], [{ itemId: UUID, qty: 1 }], {}]);
  return { itemId: UUID, qty: 1, extra: "dropped" };
};
const lines = (r: Rng): unknown => {
  const k = r.int(0, 9);
  if (k <= 5) return Array.from({ length: r.int(1, 3) }, () => lineOf(r));
  if (k === 6) return r.pick([[], "x", null, 5, {}, UUID]);
  if (k === 7) return Array.from({ length: 31 }, () => ({ itemId: UUID, qty: 1 }));
  if (k === 8) return Array.from({ length: 30 }, () => ({ itemId: UUID, qty: 1 }));
  return [{ itemId: UUID, qty: 1 }, lineOf(r)];
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  studentId: uuids,
  planId: uuids,
  lines,
  clientRequestId: texts,
  amount: within(1, 100_000_000),
  delta: within(-100_000_000, 100_000_000),
  method: (r) =>
    r.chance(0.6) ? r.pick(["cash", "card", "online", "bank-transfer", "other"]) : texts(r),
  reference: texts,
  note: texts,
  reason: (r) => (r.chance(0.5) ? r.pick(["Duplicate order", "  Wrong dish  "]) : texts(r)),
  restock: bool,
  limit: within(1, 100_000_000),
  name: (r) => (r.chance(0.5) ? r.pick(["Dal rice", "  Veg wrap  "]) : texts(r)),
  slot: (r) => (r.chance(0.6) ? r.pick(["breakfast", "lunch", "snack", "dinner"]) : texts(r)),
  price: within(0, 100_000_000),
  allergens: listOf(ALLERGENS, 10),
  diets: listOf(DIETS, 6),
  checked: bool,
  planMeal: bool,
  available: bool,
  weekdays: within(1, 127),
  stock: within(0, 100_000),
  fromDay: day,
  toDay: day,
  day,
  retired: (r) => (r.chance(0.6) ? r.pick(["true", "false"]) : texts(r)),
  state: (r) => (r.chance(0.6) ? r.pick(["upcoming", "running", "ended", "cancelled"]) : texts(r)),
  status: (r) => (r.chance(0.6) ? r.pick(["paid", "refunded"]) : texts(r)),
  kind: (r) =>
    r.chance(0.6)
      ? r.pick([
          "topup",
          "purchase",
          "refund",
          "plan",
          "adjustment",
          "sale.blocked",
          "item.saved",
          "diet.changed",
        ])
      : texts(r),
  q: texts,
  unknown: texts,
};
const PAGE = ["limit", "offset"];
const OF: Record<Dto, readonly string[]> = {
  order: ["studentId", "lines", "clientRequestId", "unknown"],
  topup: ["studentId", "amount", "method", "reference", "note", "clientRequestId", "unknown"],
  refund: ["restock", "reason", "unknown"],
  adjust: ["studentId", "delta", "reason", "unknown"],
  limit: ["limit", "unknown"],
  item: [
    "name",
    "slot",
    "price",
    "allergens",
    "diets",
    "checked",
    "planMeal",
    "available",
    "weekdays",
    "stock",
    "unknown",
  ],
  plan: ["name", "slot", "price", "weekdays", "unknown"],
  enrol: ["studentId", "planId", "fromDay", "toDay", "unknown"],
  diet: ["allergens", "diets", "note", "unknown"],
  lookup: ["q", "unknown"],
  orders: ["day", "studentId", "status", ...PAGE, "unknown"],
  wallets: ["q", ...PAGE, "unknown"],
  ledger: ["studentId", "day", "kind", ...PAGE, "unknown"],
  log: ["kind", ...PAGE, "unknown"],
  day: ["day", "unknown"],
  items: ["retired", "unknown"],
  enrolments: ["studentId", "state", ...PAGE, "unknown"],
  diets: ["q", ...PAGE, "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];
// A valid body is far likelier when most of its fields are present and valid: give each DTO a
// "good" body to start from, then break some fields.
const GOOD: Partial<Record<Dto, Record<string, unknown>>> = {
  order: { studentId: UUID, lines: [{ itemId: UUID, qty: 2 }] },
  topup: { studentId: UUID, amount: 500, method: "cash" },
  refund: { reason: "Wrong dish" },
  adjust: { studentId: UUID, delta: -50, reason: "Spilled" },
  item: {
    name: "Tea",
    slot: "snack",
    price: 150,
    allergens: [],
    diets: [],
    checked: true,
    planMeal: false,
    available: true,
  },
  plan: { name: "Lunch plan", slot: "lunch", price: 5000 },
  enrol: { studentId: UUID, planId: UUID, fromDay: "2026-11-06", toDay: "2026-11-30" },
  diet: { allergens: ["peanuts"], diets: ["vegan"] },
};

await writeFixtureAsync(
  "canteen_dto",
  "legacy/src/canteen/dto/canteen.dto.ts",
  (r) => {
    if (r.chance(0.12)) {
      // Orders whose lines are the part under test: every other field is fine.
      return {
        dto: "order" as Dto,
        body: {
          studentId: UUID,
          lines: lines(r),
          ...(r.chance(0.3) ? { clientRequestId: texts(r) } : {}),
        },
      };
    }
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.03)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = isQuery ? {} : { ...GOOD[dto] };
    const keep = isQuery ? 0.5 : 0.35;
    for (const key of OF[dto]) {
      if (!r.chance(keep)) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : key === "day"
              ? String(day(r))
              : texts(r);
        if (key === "day" && r.chance(0.6)) body[key] = "2026-11-06";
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
