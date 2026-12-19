import {
  normalizeChargeNames,
  schemeProblems,
  type SchemeInput,
} from "../../../web/src/lib/domain/scholarships/scholarships.ts";
import {
  mayDecideAward,
  planAdjustments,
  type PlanCharge,
  type PlanScheme,
} from "../legacy/src/scholarships/plan.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const day = (r: Rng, lo = 2025, hi = 2027) =>
  `${pad(r.int(lo, hi), 4)}-${pad(r.int(1, 12))}-${pad(r.int(1, 28))}`;
// Few distinct due dates, so ties (which are ordered by name, then id) are common.
const DATES = ["2026-01-10", "2026-02-10", "2026-02-10", "2026-03-10", "2026-04-10", "2026-04-10"];
const NAMES = [
  "Tuition",
  "tuition",
  "Bus",
  "bus fee",
  "Bus Fee",
  "Fee 2",
  "Fee 10",
  "fee 1",
  "Fee 02",
  "Exam",
  "exam ",
  " Exam",
  "Éclair",
  "eclair",
  "Zed",
  "a-b",
  "a b",
  "A_B",
  "Lab 1a",
  "Lab 10",
  "",
];
const uuid = (r: Rng) =>
  Array.from({ length: 32 }, () => r.int(0, 15).toString(16))
    .join("")
    .replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, "$1-$2-$3-$4-$5");

function plan(r: Rng): {
  scheme: PlanScheme;
  charges: PlanCharge[];
  limits: { allowance: number | null; room: number | null };
} {
  const from = r.chance(0.7) ? "2026-01-01" : day(r);
  const to = r.chance(0.7) ? "2026-12-31" : day(r);
  const kind = r.pick(["percent", "fixed"] as const);
  const value =
    kind === "percent"
      ? r.pick([1, 500, 3333, 5000, 9999, 10_000, r.int(1, 10_000)])
      : r.int(1, 400_000);
  const charges: PlanCharge[] = Array.from({ length: r.int(0, 8) }, () => {
    const amount = r.pick([1, 99, 1000, 12_345, r.int(1, 2_000_000)]);
    const discount = r.chance(0.2) ? r.int(0, amount) : 0;
    const paid = r.chance(0.3) ? r.int(0, Math.max(0, amount - discount + 3)) : 0;
    return {
      id: uuid(r),
      name: r.pick(NAMES),
      // Some fall exactly on the first or the last day the scheme covers, where an off-by-one shows.
      dueDate: r.chance(0.15) ? r.pick([from, to]) : r.chance(0.85) ? r.pick(DATES) : day(r),
      amount,
      discount,
      paid,
      covered: r.chance(0.12),
    };
  });
  const names = r.chance(0.6)
    ? []
    : normalizeChargeNames(Array.from({ length: r.int(1, 3) }, () => r.pick(NAMES)));
  return {
    scheme: { kind, value, chargeNames: names, validFrom: from, validTo: to },
    charges,
    limits: {
      allowance: kind === "fixed" ? r.int(0, 600_000) : null,
      room: r.chance(0.4) ? r.int(0, 1_500_000) : null,
    },
  };
}

writeFixture(
  "scholarships_plan",
  "legacy/src/scholarships/plan.ts",
  (r) => plan(r),
  (i) => planAdjustments(i.scheme, i.charges, i.limits),
  1000,
);

const text = (r: Rng, max: number): string =>
  r.pick([
    "",
    " ",
    "  Merit  ",
    "Needs",
    "x".repeat(max),
    "x".repeat(max + 1),
    "😀".repeat(Math.floor(max / 2) + 1),
    "a\u00a0b",
  ]);
const dayText = (r: Rng): string =>
  r.pick([
    "2026-04-01",
    "2026-12-31",
    "2025-01-01",
    "2026-5-1",
    "",
    "2026-13-45",
    "2026-04-01 ",
    "abcd-ef-gh",
  ]);
const whole = (r: Rng): number =>
  r.pick([0, -1, 1, 100, 5000, 9999, 10_000, 10_001, 1_000_000, r.int(-5, 20_000)]);

writeFixture(
  "scholarships_scheme_problems",
  "packages/shared/src/scholarships/scholarships.ts",
  (r) => {
    const input: SchemeInput = {
      name: r.chance(0.6) ? "Merit" : text(r, 80),
      description: text(r, 1000),
      funder: text(r, 120),
      eligibility: text(r, 1000),
      kind: r.pick(["percent", "fixed"] as const),
      value: whole(r),
      chargeNames: Array.from({ length: r.pick([0, 0, 1, 3, 11, 12]) }, () =>
        r.pick(["Tuition", " tuition ", "Bus", "x".repeat(81), "", "n" + r.int(0, 30)]),
      ),
      validFrom: r.chance(0.6) ? "2026-01-01" : dayText(r),
      validTo: r.chance(0.6) ? "2026-12-31" : dayText(r),
      budget: r.chance(0.5) ? null : whole(r),
      seats: r.chance(0.5) ? null : whole(r),
    };
    return { input };
  },
  (i) => schemeProblems(i.input),
);

writeFixture(
  "scholarships_normalize_charge_names",
  "packages/shared/src/scholarships/scholarships.ts",
  (r) => ({
    names: Array.from({ length: r.int(0, 8) }, () =>
      r.pick([
        "Tuition",
        "  tuition  ",
        "BUS  FEE",
        "bus fee",
        "",
        " ",
        "É",
        "é",
        "Ǆ",
        "Σ",
        "a\u00a0b",
        "a\tb",
        "x",
      ]),
    ),
  }),
  (i) => normalizeChargeNames(i.names),
);

writeFixture(
  "scholarships_may_decide",
  "legacy/src/scholarships/plan.ts",
  (r) => ({
    raisedById: r.chance(0.15) ? null : r.pick(["m1", "m2", "m3"]),
    deciderId: r.pick(["m1", "m2", "m3"]),
  }),
  (i) => mayDecideAward(i.raisedById, i.deciderId),
);
