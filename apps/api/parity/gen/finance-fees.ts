import { allocate, totalBalance, type Payable } from "../legacy/src/fees/allocation.ts";
import { chargeStatus } from "../legacy/src/fees/charge-status.ts";
import { mayDecideRefund, refundableAmount, weekBounds } from "../legacy/src/fees/refund-rules.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const day = (r: Rng, lo = 2024, hi = 2028) =>
  `${pad(r.int(lo, hi), 4)}-${pad(r.int(1, 12))}-${pad(r.int(1, 28))}`;
// Few distinct due dates, so ties (which must keep their order) are common.
const DATES = ["2026-01-10", "2026-02-10", "2026-02-10", "2026-03-10", "2026-04-10"];

function payables(r: Rng): Payable[] {
  return Array.from({ length: r.int(0, 9) }, (_, i) => ({
    id: `c${i}`,
    name: r.chance(0.2) ? "" : `Fee ${i}`,
    dueDate: r.chance(0.8) ? r.pick(DATES) : day(r),
    balance: r.chance(0.15) ? 0 : r.chance(0.1) ? -r.int(1, 500) : r.int(1, 2_000_000),
  }));
}

writeFixture(
  "fees_allocate",
  "legacy/src/fees/allocation.ts",
  (r) => {
    const list = payables(r);
    const owed = totalBalance(list);
    // Mostly within what is owed (the caller's guarantee), sometimes over, zero or negative.
    const amount = r.chance(0.12)
      ? r.int(-50, 0)
      : r.chance(0.1)
        ? owed + r.int(1, 1000)
        : owed === 0
          ? r.int(0, 100)
          : r.int(1, owed);
    return { amount, payables: list };
  },
  (i) => allocate(i.amount, i.payables),
);
writeFixture(
  "fees_total_balance",
  "legacy/src/fees/allocation.ts",
  (r) => ({ payables: payables(r) }),
  (i) => totalBalance(i.payables),
);
writeFixture(
  "fees_charge_status",
  "legacy/src/fees/charge-status.ts",
  (r) => {
    const net = r.chance(0.1) ? 0 : r.int(1, 1_000_000);
    const paid = r.pick([0, 0, net, Math.max(0, net - 1), r.int(0, net + 10)]);
    const due = day(r, 2025, 2027);
    return { net, paid, dueDate: due, today: r.chance(0.2) ? due : day(r, 2025, 2027) };
  },
  (i) => chargeStatus(i),
);
writeFixture(
  "fees_refundable_amount",
  "legacy/src/fees/refund-rules.ts",
  (r) => ({
    received: r.int(0, 5_000_000),
    approvedRefunds: r.chance(0.2) ? r.int(0, 6_000_000) : r.int(0, 1_000_000),
  }),
  (i) => refundableAmount(i.received, i.approvedRefunds),
);
writeFixture(
  "fees_may_decide_refund",
  "legacy/src/fees/refund-rules.ts",
  (r) => ({
    raisedById: r.chance(0.15) ? null : r.pick(["m1", "m2", "m3"]),
    deciderId: r.pick(["m1", "m2", "m3"]),
  }),
  (i) => mayDecideRefund(i.raisedById, i.deciderId),
);
// Years 1000 and up only. Below 100 Date.UTC reads the year as 19xx, and below 1000 the legacy prints the
// year without zero padding ("203-06-06"); the Rust port documents both under `# Differs from the legacy`.
writeFixture(
  "fees_week_bounds",
  "legacy/src/fees/refund-rules.ts",
  (r) => ({
    isoDate: `${pad(r.chance(0.8) ? r.int(1990, 2040) : r.int(1000, 9998), 4)}-${pad(r.int(1, 12))}-${pad(r.int(1, 28))}`,
  }),
  (i) => weekBounds(i.isoDate),
);
