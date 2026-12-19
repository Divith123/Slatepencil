// The canteen's pure rules, run by the real legacy functions in packages/shared/src/canteen.
import {
  ALLERGENS,
  DIETS,
  blockSentence,
  describeBlock,
  dietBlocks,
  tidyList,
} from "../../../web/src/lib/domain/canteen/diet.ts";
import {
  CANTEEN_LIMITS,
  LEDGER_KINDS,
  SLOTS,
  balanceAfter,
  decideSale,
  deltaFits,
} from "../../../web/src/lib/domain/canteen/ledger.ts";
import {
  coversDay,
  enrolmentProblem,
  enrolmentState,
  orderProblem,
  priceLines,
} from "../../../web/src/lib/domain/canteen/pricing.ts";
import { longDate } from "../../../web/src/lib/domain/certificates/certificates.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const subset = <T>(r: Rng, all: readonly T[], p: number): T[] => all.filter(() => r.chance(p));

const person = (r: Rng) =>
  r.chance(0.15)
    ? null
    : { allergens: subset(r, ALLERGENS, 0.2), diets: subset(r, DIETS, r.pick([0, 0.2, 0.5])) };
const dish = (r: Rng) => ({
  allergens: subset(r, ALLERGENS, 0.25),
  diets: subset(r, DIETS, r.pick([0.1, 0.4, 0.7])),
  checked: r.chance(0.8),
});

writeFixture(
  "canteen_diet_blocks",
  "packages/shared/src/canteen/diet.ts",
  (r) => ({
    person: person(r),
    dish: dish(r),
    dishName: r.pick(["Peanut slice", "Tea", "Dal rice", "{x}"]),
  }),
  (i) => {
    const blocks = dietBlocks(i.person, i.dish);
    return {
      blocks,
      reasons: blocks.map(describeBlock),
      sentence: blockSentence(i.dishName, blocks),
    };
  },
);

writeFixture(
  "canteen_tidy_list",
  "packages/shared/src/canteen/diet.ts",
  (r) => {
    const which = r.pick(["allergens", "diets"] as const);
    const pool = which === "allergens" ? ALLERGENS : DIETS;
    const values = Array.from({ length: r.int(0, 9) }, () =>
      r.chance(0.8) ? r.pick(pool) : r.pick(["nonsense", "", "Milk", "VEGAN", "vegan "]),
    );
    return { which, values };
  },
  (i) => tidyList(i.which === "allergens" ? ALLERGENS : DIETS, i.values),
);

const MAX = CANTEEN_LIMITS.maxAmount;
const BALANCE = CANTEEN_LIMITS.maxBalance;
const amounts = (r: Rng): number =>
  r.pick([
    0,
    1,
    -1,
    2,
    -2,
    150,
    -150,
    MAX,
    -MAX,
    MAX + 1,
    -MAX - 1,
    5_000,
    -5_000,
    999_999_999,
    1_000_000_000,
  ]);

writeFixture(
  "canteen_delta_fits",
  "packages/shared/src/canteen/ledger.ts",
  (r) => ({
    kind: r.pick(LEDGER_KINDS),
    delta: r.chance(0.8) ? amounts(r) : r.int(-MAX * 2, MAX * 2),
  }),
  (i) => deltaFits(i.kind, i.delta),
);

writeFixture(
  "canteen_balance_after",
  "packages/shared/src/canteen/ledger.ts",
  (r) => ({
    balance: r.pick([0, 1, 100, 5_000, BALANCE - 1, BALANCE, r.int(0, BALANCE)]),
    delta: r.chance(0.8) ? amounts(r) : r.int(-BALANCE, BALANCE),
  }),
  (i) => balanceAfter(i.balance, i.delta),
);

writeFixture(
  "canteen_decide_sale",
  "packages/shared/src/canteen/ledger.ts",
  (r) => ({
    wallet: {
      balance: r.pick([0, 100, 500, 1_000, r.int(0, 5_000)]),
      dailyLimit: r.chance(0.4) ? null : r.pick([100, 500, 1_000, r.int(1, 5_000)]),
      spentToday: r.pick([0, 0, 100, 500, r.int(0, 3_000)]),
    },
    total: r.pick([-5, 0, 1, 100, 500, 1_000, r.int(0, 6_000)]),
  }),
  (i) => decideSale(i.wallet, i.total),
);

const ids = ["a", "b", "c", "d"];
writeFixture(
  "canteen_order_problem",
  "packages/shared/src/canteen/pricing.ts",
  (r) => {
    const n = r.pick([0, 1, 2, 3, 3, 5, 5, 30, 31, 32]);
    const lines = Array.from({ length: n }, (_, k) => ({
      itemId: r.chance(n <= 5 ? 0.2 : 0) ? r.pick(ids) : `item-${k}`,
      qty: r.chance(0.9) ? r.pick([1, 1, 2, 5, 20]) : r.pick([0, 21, -1, 100]),
    }));
    return { lines };
  },
  (i) => orderProblem(i.lines),
);

const DAYS = [
  "2026-11-02",
  "2026-11-03",
  "2026-11-04",
  "2026-11-05",
  "2026-11-06",
  "2026-11-07",
  "2026-11-08",
];
const day = (r: Rng) => r.pick(DAYS);
const slot = (r: Rng) => r.pick(SLOTS);
writeFixture(
  "canteen_price_lines",
  "packages/shared/src/canteen/pricing.ts",
  (r) => {
    const n = r.int(1, 5);
    const lines = Array.from({ length: n }, (_, k) => ({
      itemId: `item-${k}`,
      name: `Dish ${k}`,
      slot: slot(r),
      unitPrice: r.pick([0, 50, 150, 800, 1_250, r.int(0, 100_000)]),
      qty: r.pick([1, 1, 2, 3, 20]),
      planMeal: r.chance(0.7),
    }));
    const covers = Array.from({ length: r.int(0, 3) }, (_, k) => ({
      enrolmentId: `enrol-${k}`,
      slot: r.chance(0.8) ? (r.pick(lines) as { slot: string }).slot : slot(r),
      fromDay: r.pick(["2026-10-01", "2026-10-01", "2026-11-03", "2026-11-06", "2026-11-09"]),
      toDay: r.pick(["2026-11-05", "2026-11-06", "2026-11-30", "2026-12-31", "2026-12-31"]),
      weekdays: r.chance(0.6) ? null : r.int(1, 127),
    }));
    const usedSlots = subset(r, SLOTS, 0.2);
    return { lines, covers, day: day(r), usedSlots };
  },
  (i) => {
    const priced = priceLines(i.lines, i.covers, i.day, i.usedSlots);
    return {
      total: priced.total,
      coveredSlots: priced.coveredSlots,
      lines: priced.lines.map((l) => ({
        itemId: l.itemId,
        coveredQty: l.coveredQty,
        enrolmentId: l.enrolmentId,
        lineTotal: l.lineTotal,
      })),
    };
  },
);

writeFixture(
  "canteen_covers_day",
  "packages/shared/src/canteen/pricing.ts",
  (r) => ({
    cover: {
      enrolmentId: "e",
      slot: slot(r),
      fromDay: r.pick(["2026-11-01", "2026-11-03", "2026-11-06"]),
      toDay: r.pick(["2026-11-05", "2026-11-06", "2026-11-30"]),
      weekdays: r.chance(0.4) ? null : r.int(1, 127),
    },
    day: day(r),
  }),
  (i) => coversDay(i.cover, i.day),
);

const planDays = (r: Rng): string =>
  r.chance(0.85)
    ? r.pick([
        "2026-11-05",
        "2026-11-06",
        "2026-11-06",
        "2026-11-07",
        "2026-11-30",
        "2027-12-15",
        "2027-12-16",
        "2028-01-10",
        "2028-02-29",
      ])
    : r.pick([
        "2026-11-05",
        "2026-11-06",
        "2026-11-07",
        "2026-11-30",
        "2027-12-15",
        "2027-12-16",
        "2028-02-29",
        "2026-02-30",
        "2026-13-01",
        "26-11-06",
        "",
        "not a day",
      ]);
writeFixture(
  "canteen_enrolment_problem",
  "packages/shared/src/canteen/pricing.ts",
  (r) => ({
    period: { fromDay: planDays(r), toDay: planDays(r) },
    today: "2026-11-06",
    sameSlot: Array.from({ length: r.int(0, 2) }, () => ({
      fromDay: r.pick(["2026-10-01", "2026-11-07", "2026-12-01"]),
      toDay: r.pick(["2026-11-06", "2026-11-20", "2026-12-31"]),
    })),
  }),
  (i) => enrolmentProblem(i.period, i.today, i.sameSlot),
);

writeFixture(
  "canteen_enrolment_state",
  "packages/shared/src/canteen/pricing.ts",
  (r) => ({
    period: {
      fromDay: r.pick(["2026-11-01", "2026-11-06", "2026-11-10"]),
      toDay: r.pick(["2026-11-06", "2026-11-20"]),
    },
    status: r.pick(["active", "active", "cancelled"] as const),
    today: r.pick([
      "2026-10-31",
      "2026-11-01",
      "2026-11-06",
      "2026-11-10",
      "2026-11-20",
      "2026-11-21",
    ]),
  }),
  (i) => enrolmentState({ ...i.period, status: i.status }, i.today),
);

writeFixture(
  "canteen_long_date",
  "packages/shared/src/certificates/certificates.ts",
  (r) => ({
    day: r.chance(0.9)
      ? `${String(r.pick([1999, 2024, 2026, 2027, 9999, 1])).padStart(4, "0")}-${String(r.int(1, 12)).padStart(2, "0")}-${String(r.int(1, 28)).padStart(2, "0")}`
      : r.pick([
          "",
          "x",
          "2026-13-01",
          "2026-00-10",
          "0000-01-01",
          "2026-5",
          "2026-10-27T10:00:00Z",
          "abcd-ef-gh",
        ]),
  }),
  (i) => longDate(i.day),
);
