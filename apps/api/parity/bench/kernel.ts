/**
 * The legacy side of the benchmark: the same batches as crates/bench-kernel, run through the real
 * TypeScript (packages/shared money and legacy fees), folded into the same FNV-1a checksum.
 *
 *   tsx parity/bench/kernel.ts <batches>
 *
 * Equal checksums on the same batch count prove both sides did the same work.
 */
import { formatMoney, parseMoney, toInputValue } from "../../../web/src/lib/domain/money/index.ts";
import { allocate } from "../legacy/src/fees/allocation.ts";
import { chargeStatus } from "../legacy/src/fees/charge-status.ts";
import { weekBounds } from "../legacy/src/fees/refund-rules.ts";
import { rng } from "../lib/prng.ts";

const CURRENCIES = ["USD", "INR", "JPY", "KWD", "EUR"] as const;
const CHARGES = 8;
const pad = (n: number) => String(n).padStart(2, "0");

class Fold {
  h = 0x811c9dc5;
  word(v: number): void {
    let x = v >>> 0;
    for (let i = 0; i < 4; i++) {
      this.h = Math.imul((this.h ^ (x & 0xff)) >>> 0, 0x01000193) >>> 0;
      x >>>= 8;
    }
  }
  amount(v: number): void {
    const big = BigInt.asUintN(64, BigInt(v));
    this.word(Number(big & 0xffffffffn));
    this.word(Number(big >> 32n));
  }
  text(s: string): void {
    this.word(s.length);
    for (let i = 0; i < s.length; i++) this.word(s.charCodeAt(i));
  }
}

/** The generator draws floor(next * span) from 32 random bits over 2^32; the Rust side does the same in f64. */
function ints(seed: number) {
  const r = rng(seed);
  return (lo: number, hi: number) => r.int(lo, hi);
}

function batch(seed: number, fold: Fold): void {
  const int = ints(seed);
  const currency = CURRENCIES[int(0, 4)] as string;
  const charges: { net: number; paid: number; due: string }[] = [];
  for (let i = 0; i < CHARGES; i++) {
    const net = int(1, 2_000_000);
    const paid = int(0, 4) === 0 ? net : int(0, net);
    charges.push({ net, paid, due: `2026-${pad(int(1, 12))}-${pad(int(1, 28))}` });
  }
  const today = `2026-${pad(int(1, 12))}-${pad(int(1, 28))}`;
  const owed = charges.reduce((sum, c) => sum + Math.max(0, c.net - c.paid), 0);
  const amount = int(0, owed);

  fold.word(seed);
  const lines = allocate(
    amount,
    charges.map((c, i) => ({
      id: `c${i}`,
      name: `Fee ${i}`,
      dueDate: c.due,
      balance: c.net - c.paid,
    })),
  );
  fold.word(lines.length);
  for (const line of lines) {
    fold.text(line.chargeId);
    fold.text(line.description);
    fold.amount(line.amount);
  }
  const index = { paid: 0, partial: 1, unpaid: 2, overdue: 3 } as const;
  for (const c of charges)
    fold.word(index[chargeStatus({ net: c.net, paid: c.paid, dueDate: c.due, today })]);
  fold.text(formatMoney(amount, currency));
  const typed = toInputValue(amount, currency);
  fold.text(typed);
  fold.amount(parseMoney(typed, currency) ?? -1);
  const week = weekBounds(today);
  fold.text(week.from);
  fold.text(week.to);
}

export function run(batches: number): number {
  const fold = new Fold();
  for (let seed = 1; seed <= batches; seed++) batch(seed, fold);
  return fold.h;
}

if (import.meta.main) {
  const batches = Number(process.argv[2]);
  if (!Number.isInteger(batches) || batches < 1) {
    console.error("usage: tsx parity/bench/kernel.ts <batches>");
    process.exit(2);
  }
  run(Math.max(1, Math.floor(batches / 10)));
  const started = performance.now();
  const checksum = run(batches);
  const ms = performance.now() - started;
  console.log(JSON.stringify({ stage: "legacy", batches, checksum, ms: Number(ms.toFixed(3)) }));
}
