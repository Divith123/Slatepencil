import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const shared = await import("../../../web/src/lib/domain/curriculum/curriculum.ts");

const DAYS = ["2026-01-01", "2026-02-01", "2026-03-01", null, null];
const LINEAGES = ["l1", "l2", "l3", "l4", "l5", "l6"];

function topic(r: Rng): Record<string, unknown> {
  const t: Record<string, unknown> = {
    title: r.chance(0.12)
      ? r.pick(["", "  ", "\u00a0"])
      : r.pick(["Fractions", " Decimals ", "Ratios"]),
    outcomes: r.pick(["", "Add", "a\nb"]),
    plannedBy: r.chance(0.1) ? r.pick(["2026-2-1", "x", ""]) : r.pick(DAYS),
    lessons: r.chance(0.12) ? r.pick([-1, 201, 1000]) : r.int(0, 200),
  };
  if (r.chance(0.5)) t.lineage = r.chance(0.1) ? "" : r.pick(LINEAGES);
  return t;
}

function units(r: Rng): unknown[] {
  const big = r.chance(0.05);
  const n = big ? r.int(40, 42) : r.int(0, 4);
  return Array.from({ length: n }, () => ({
    title: r.chance(0.12) ? r.pick(["", " "]) : r.pick(["Number", " Geometry ", "Data"]),
    topics: Array.from({ length: big ? r.int(0, 2) : r.int(0, 5) }, () => topic(r)),
  }));
}

writeFixture(
  "curriculum_rules",
  "packages/shared/src/curriculum/curriculum.ts",
  (r) => {
    const op = r.pick(["plan", "progress", "percent"]);
    if (op === "plan") {
      // Now and then a plan with more topics than the limit allows.
      if (r.chance(0.04)) {
        return {
          op,
          units: Array.from({ length: 8 }, (_, u) => ({
            title: `Unit ${u}`,
            topics: Array.from({ length: 55 }, (__, t) => ({
              lineage: `u${u}t${t}`,
              title: "T",
              outcomes: "",
              plannedBy: null,
              lessons: 1,
            })),
          })),
        };
      }
      return { op, units: units(r) };
    }
    if (op === "percent")
      return { op, part: r.int(0, 300), whole: r.chance(0.1) ? 0 : r.int(1, 300) };
    const topics = Array.from({ length: r.int(0, 6) }, (_, i) => ({
      lineage: LINEAGES[i] as string,
      plannedBy: r.pick(DAYS),
    }));
    return {
      op,
      topics,
      covered: LINEAGES.filter(() => r.chance(0.4)),
      today: r.pick(["2026-01-15", "2026-02-01", "2026-03-02"]),
    };
  },
  (i) => {
    if (i.op === "plan") return { ok: shared.planProblems(i.units as never) };
    if (i.op === "percent") return { ok: shared.percentOf(i.part as number, i.whole as number) };
    const one = shared.progressOf(
      i.topics as never,
      new Set(i.covered as string[]),
      i.today as string,
    );
    return { ok: [one, shared.sumProgress([one, one])] };
  },
);
