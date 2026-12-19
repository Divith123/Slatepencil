// The journal is made by `journalEntries`, which reads four tables through a drizzle `select` chain. The
// chain here answers each table with the rows a seed drew, so the real legacy function (the filters
// by day, the derivation of each entry, the ordering) runs on them; the CSV is the real `csvOf`.
import { dateIn } from "../legacy/src/shared/utils/calendar.ts";
import { csvOf } from "../legacy/src/accounting/csv.ts";
import { journalEntries } from "../legacy/src/accounting/events.ts";
import { journalColumns, journalRows } from "../legacy/src/accounting/journal.ts";
import { feeCharge, feePayment, feeRefund, payRun } from "../legacy/src/database/schema/index.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const day = (r: Rng) => `2026-${pad(r.int(1, 4))}-${pad(r.int(1, 6))}`;
const METHODS = ["cash", "cheque", "bank-transfer", "card", "online", "other"] as const;
const ZONES = ["UTC", "Asia/Kolkata", "America/New_York", "Pacific/Auckland", "Not/AZone"];
const NAMES = ["Tuition", "Bus, term 1", 'Lab "A"', "Fee\nline", "it's", "Plain", "é"];

function source(byTable: Map<object, unknown[]>) {
  const select = () => {
    let last: object | undefined;
    const link = {
      from: (t: object) => {
        last = t;
        return link;
      },
      innerJoin: () => link,
      where: () => link,
      groupBy: () => link,
      // A drizzle query is awaitable; this double has to be too.
      then: (resolve: (value: unknown[]) => unknown, reject: (reason: unknown) => unknown) =>
        Promise.resolve(byTable.get(last as object) ?? []).then(resolve, reject),
    };
    return link;
  };
  return { select } as never;
}

await writeFixtureAsync(
  "accounting_journal",
  "legacy/src/accounting/{journal,events,csv}.ts",
  (r) => {
    const timezone = r.pick(ZONES);
    const charges = Array.from({ length: r.int(0, 5) }, (_, i) => {
      const amount = r.pick([1, 1000, 150_050, r.int(1, 9_000_000)]);
      return {
        id: `c${i}-${r.int(0, 9)}`,
        name: r.pick(NAMES),
        amount,
        discount: r.chance(0.3) ? r.int(0, amount) : 0,
        dueDate: day(r),
      };
    });
    const payments = Array.from({ length: r.int(0, 5) }, (_, i) => ({
      id: `p${i}-${r.int(0, 9)}`,
      receiptNumber: r.pick([1, 7, 42, 12_345, r.int(1, 99_999)]),
      amount: r.int(1, 5_000_000),
      method: r.pick(METHODS),
      paidOn: day(r),
    }));
    const instant = () =>
      new Date(Date.UTC(2026, r.int(0, 4), r.int(1, 28), r.int(0, 23), r.int(0, 59)));
    const refunds = Array.from({ length: r.int(0, 4) }, (_, i) => {
      const decidedAt = instant();
      return {
        id: `r${i}-${r.int(0, 9)}`,
        amount: r.int(1, 900_000),
        decidedAt,
        method: r.pick(METHODS),
        receiptNumber: r.int(1, 500),
        decidedOn: dateIn(timezone, decidedAt),
      };
    });
    const runs = Array.from({ length: r.int(0, 3) }, (_, i) => {
      const postedAt = instant();
      const gross = r.int(1, 900_000);
      const deductions = r.chance(0.3) ? 0 : r.int(0, gross);
      return {
        id: `u${i}-${r.int(0, 9)}`,
        year: 2026,
        month: r.int(1, 12),
        postedAt,
        gross,
        deductions,
        net: gross - deductions,
        postedOn: dateIn(timezone, postedAt),
      };
    });
    const from = r.chance(0.3) ? undefined : day(r);
    const to = from === undefined ? undefined : r.chance(0.5) ? "2026-04-30" : day(r);
    return {
      currency: r.pick(["USD", "INR", "JPY", "KWD"]),
      timezone,
      period: from === undefined || to === undefined ? null : { from, to },
      charges,
      payments,
      refunds,
      runs,
    };
  },
  async (i) => {
    const data = new Map<object, unknown[]>([
      [feeCharge, i.charges],
      [feePayment, i.payments],
      [feeRefund, i.refunds],
      [payRun, i.runs],
    ]);
    const entries = await journalEntries(source(data), "w", i.timezone, i.period ?? undefined);
    const rows = journalRows(entries, i.currency);
    return { entries, rows, csv: csvOf(journalColumns(i.currency), rows) };
  },
  400,
);
