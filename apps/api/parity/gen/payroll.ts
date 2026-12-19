import {
  monthRange,
  parseAmount,
  parseLabel,
  parsePeriod,
  perDiem,
  staffName,
  workingDaysBetween,
} from "../legacy/src/payroll/payroll-shared.ts";
import { isWorkingDay, weekDayOf } from "../legacy/src/shared/utils/calendar.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const WEEKS = [
  ["mon", "tue", "wed", "thu", "fri"],
  ["mon", "tue", "wed", "thu", "fri", "sat"],
  ["sun", "mon", "tue", "wed", "thu"],
  ["sat", "sun"],
  ["mon"],
  [],
];
const SATURDAYS = ["none", "second", "first-third", "second-fourth", "weekly", ""];
const calendar = (r: Rng) => ({
  workingWeek: r.pick(WEEKS),
  saturdayOff: r.pick(SATURDAYS),
});

/** The message of what a legacy rule throws, or its value. */
function outcome<T>(run: () => T): { ok: T } | { err: string } {
  try {
    return { ok: run() };
  } catch (e) {
    return { err: (e as Error).message };
  }
}

writeFixture(
  "payroll_period",
  "legacy/src/payroll/payroll-shared.ts",
  (r) => {
    const odd: unknown[] = [
      null,
      undefined,
      "2026",
      "x",
      2026.7,
      NaN,
      true,
      1999,
      2101,
      2000,
      2100,
    ];
    const month: unknown[] = [0, 1, 2, 6, 12, 13, -1, 3.9, "3", null, undefined];
    return {
      year: r.chance(0.25) ? r.pick(odd) : r.int(2000, 2100),
      month: r.chance(0.25) ? r.pick(month) : r.int(1, 12),
    };
  },
  (i) => {
    const raw = { year: i.year, month: i.month };
    const parsed = outcome(() => parsePeriod(raw));
    return "ok" in parsed ? { ...parsed, range: monthRange(parsed.ok) } : parsed;
  },
);

writeFixture(
  "payroll_working_days",
  "legacy/src/payroll/payroll-shared.ts",
  (r) => {
    const year = r.int(2023, 2028);
    const month = r.int(1, 12);
    const day = r.int(1, 28);
    const from = `${year}-${pad(month)}-${pad(day)}`;
    const span = r.pick([0, 0, 1, 6, 7, 20, 31, 62, 200]);
    const to = new Date(`${from}T00:00:00Z`);
    to.setUTCDate(to.getUTCDate() + span);
    const basic = r.chance(0.1) ? 0 : r.chance(0.3) ? r.int(1, 99) * 22_000 : r.int(1, 90_000_000);
    return {
      calendar: calendar(r),
      from,
      to: to.toISOString().slice(0, 10),
      year,
      month,
      basic,
      day: from,
    };
  },
  (i) => ({
    open: isWorkingDay(i.day, i.calendar),
    weekday: weekDayOf(i.day),
    days: workingDaysBetween(i.calendar, i.from, i.to),
    perDiem: perDiem(i.basic, i.calendar, { year: i.year, month: i.month }),
  }),
);

writeFixture(
  "payroll_text",
  "legacy/src/payroll/payroll-shared.ts",
  (r) => {
    const labels: unknown[] = [
      "Basic",
      "  House   rent ",
      "",
      "   ",
      "x".repeat(60),
      "x".repeat(61),
      "x".repeat(120),
      "x".repeat(121),
      "😀".repeat(30),
      "😀".repeat(31),
      "a\u00a0b\n c",
      5,
      null,
      undefined,
      {},
    ];
    const amounts: unknown[] = [1, 100, 2_200_000, 0, -5, 2.5, "40", "x", "", null, true, NaN];
    return {
      label: r.pick(labels),
      max: r.pick([60, 120]),
      amount: r.pick(amounts),
      first: r.pick(["Nila", " Nila ", "", "A  B"]),
      last: r.pick(["Menon", "", " ", "Van   Der Berg", "\u00a0Rao\n"]),
    };
  },
  (i) => ({
    label: outcome(() => parseLabel(i.label, i.max)),
    amount: outcome(() => parseAmount(i.amount, "the claim")),
    name: staffName({ firstName: i.first, lastName: i.last }),
  }),
);
