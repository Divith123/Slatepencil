import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

// validation.ts imports the settings module, which reads the environment when it loads.
Object.assign(process.env, SYNTHETIC_ENV);
const { yearName, yearContaining, yearAfter, startMonthOf } =
  await import("../legacy/src/academic/year-defaults.ts");
const { dateOf, label, assertWithin, assertOrdered } =
  await import("../legacy/src/academic/validation.ts");
const { workingWeekOf } = await import("../legacy/src/shared/utils/calendar.ts");

const LEGACY = "legacy/src/academic/*.ts";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const day = (r: Rng) => `${r.int(1990, 2100)}-${pad(r.int(1, 12))}-${pad(r.int(1, 28))}`;
const edgeDay = (r: Rng) =>
  r.pick([
    "2024-02-29",
    "2026-12-31",
    "2026-01-01",
    "2026-03-31",
    "2028-02-29",
    "2100-02-28",
    "2000-02-29",
    "1999-12-31",
    "2026-04-01",
    "2025-03-31",
  ]);
const anyDay = (r: Rng) => (r.chance(0.3) ? edgeDay(r) : day(r));
const COUNTRIES = [
  "IN",
  "in",
  " In ",
  "PK",
  "BD",
  "LK",
  "NP",
  "US",
  "CA",
  "GB",
  "IE",
  "FR",
  "DE",
  "AE",
  "SA",
  "AU",
  "SG",
  "MY",
  "ZA",
  "NZ",
  "ZZ",
  "",
  "  ",
  "usa",
  "ıN",
  "ß",
  "gb\u00a0",
];

writeFixture(
  "academic_year_span",
  LEGACY,
  (r) => {
    const kind = r.pick(["name", "containing", "after", "month"] as const);
    if (kind === "name") return { kind, a: anyDay(r), b: anyDay(r) };
    if (kind === "containing") return { kind, a: r.pick(COUNTRIES), b: anyDay(r) };
    if (kind === "month") return { kind, a: r.pick(COUNTRIES), b: "" };
    return { kind, a: anyDay(r), b: "" };
  },
  (i) => {
    if (i.kind === "name") return { name: yearName(i.a, i.b) };
    if (i.kind === "month") return { month: startMonthOf(i.a) };
    return i.kind === "containing" ? yearContaining(i.a, i.b) : yearAfter(i.a);
  },
  400,
);

const dates: unknown[] = [
  "2026-02-28",
  "2026-02-29",
  "2024-02-29",
  "2026-02-30",
  "2026-04-31",
  "2026-06-31",
  "2026-13-01",
  "2026-00-10",
  "2026-01-00",
  "2026-01-32",
  "0000-01-01",
  "0001-01-01",
  "9999-12-31",
  "2026-1-1",
  " 2026-01-01",
  "2026-01-01 ",
  "2026-01-01T00:00:00Z",
  "",
  "x",
  null,
  5,
  true,
  {},
  [],
  "٢٠٢٦-٠١-٠١",
  "2026/01/01",
  "2026-01-01\n",
];
const isReal = (v: unknown): boolean => {
  if (typeof v !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(v) || v.startsWith("0000")) return false;
  const [y, m, d] = v.split("-").map(Number) as [number, number, number];
  const t = new Date(Date.UTC(2000, m - 1, d));
  t.setUTCFullYear(y);
  return t.getUTCFullYear() === y && t.getUTCMonth() === m - 1 && t.getUTCDate() === d;
};
const legacyDate = (value: unknown): { ok: string } | { err: string } => {
  try {
    return { ok: dateOf(value, "X") };
  } catch (e) {
    return { err: (e as Error).message };
  }
};
// A day that does not exist is where the Rust deliberately differs from the legacy: the legacy let
// 2026-02-30 through (JavaScript's lenient Date.parse) and the database then failed with a 500. For
// those inputs the fixture records only that the day is not real, and whether the legacy took it.
writeFixture(
  "academic_date_of",
  LEGACY,
  (r) => {
    const value = r.chance(0.8)
      ? r.pick(dates)
      : `${r.int(1, 2200)}-${pad(r.int(0, 13))}-${pad(r.int(0, 33))}`;
    return { value, real: isReal(value), legacyAccepts: "ok" in legacyDate(value) };
  },
  (i) =>
    i.real
      ? { real: true, ...legacyDate(i.value) }
      : { real: false, legacyAccepts: i.legacyAccepts },
  400,
);

const labels: unknown[] = [
  "  a  b ",
  "",
  "   ",
  "\u00a0x\u00a0",
  5,
  null,
  true,
  {},
  [],
  "x".repeat(59),
  "x".repeat(60),
  "x".repeat(61),
  "é".repeat(60),
  "😀".repeat(30),
  "😀".repeat(31),
  "a\t\nb",
  "a\u2003b",
  "\ufeffa\ufeff",
  "a\u200bb",
  " \u3000 ",
  "x ".repeat(35),
];
writeFixture(
  "academic_label",
  LEGACY,
  (r) => ({ value: r.pick(labels), max: r.pick([20, 60, 240]) }),
  (i) => {
    try {
      return { ok: label(i.value, i.max, "F") };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
);

const attempt = (f: () => void) => {
  try {
    f();
    return { ok: true };
  } catch (e) {
    return { err: (e as Error).message };
  }
};

writeFixture(
  "academic_ranges",
  LEGACY,
  (r) => {
    const a = anyDay(r),
      b = anyDay(r),
      c = anyDay(r);
    return { a, b, c };
  },
  (i) => {
    return {
      ordered: attempt(() => assertOrdered(i.a, i.b)),
      within: attempt(() =>
        assertWithin(i.c, { startDate: i.a, endDate: i.b } as never, "Term start date"),
      ),
    };
  },
);

const weeks: unknown[] = [
  undefined,
  null,
  "mon",
  [],
  ["mon"],
  ["mon", "mon", "tue"],
  ["sun", "mon"],
  ["xyz", "fri"],
  [1, "sat"],
  ["MON"],
  { 0: "mon" },
  5,
  ["mon", "tue", "wed", "thu", "fri", "sat", "sun"],
  ["tue", null, "tue"],
];
writeFixture(
  "academic_working_week",
  LEGACY,
  (r) => ({ value: r.pick(weeks) }),
  (i) => ({ week: workingWeekOf(i.value) }),
);
