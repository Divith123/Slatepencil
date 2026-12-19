// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/academic-rollover.ts`):
// the rollover service is a decorated class, and tsx reads the decorator settings from that tsconfig.
//
// The rules under test are the legacy's own: `plan.ts`, and the service's private `resolve` and
// `describe` run on a state a seed drew. The only thing replaced is the database handle, which answers
// the one query `describe` makes (how many exams of the ending year are drafts).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { defaultDestinations, inOrder, readPlan } = await import("../legacy/src/rollover/plan.ts");
const { RolloverRepository } = await import("../legacy/src/rollover/rollover.repository.ts");
const { RolloverService } = await import("../legacy/src/rollover/rollover.service.ts");

const repository = new RolloverRepository(null as never);
const NAMES = ["Class 1", "Class 2", "Class 10", "class 3", "Nursery", "Grade A", "BSc", "Z", "é"];
const SECTIONS = ["A", "B", "a", "C", "Year 1", "Year 2", "Year 10", "year 3", "1", ""];

interface World {
  classes: {
    id: string;
    name: string;
    position: number;
    sections: { id: string; name: string }[];
  }[];
  sitters: { id: string; name: string; classId: string; sectionId: string | null }[];
  capacities: [string, number][];
}

function world(r: Rng): World {
  let sectionNo = 0;
  const classes = Array.from({ length: r.int(1, 5) }, (_, i) => ({
    id: `c${i}`,
    name: r.pick(NAMES),
    position: r.pick([0, 1, 2, 3, i, i]),
    sections: Array.from({ length: r.int(0, 4) }, () => ({
      id: `s${sectionNo++}`,
      name: r.pick(SECTIONS),
    })),
  }));
  const everySection = classes.flatMap((c) => c.sections);
  const sitters = Array.from({ length: r.int(0, 14) }, (_, i) => {
    const home = r.pick(classes);
    const roll = r.next();
    const sectionId =
      roll < 0.15 || home.sections.length === 0
        ? null
        : roll < 0.2 && everySection.length > 0
          ? r.pick(everySection).id
          : r.pick(home.sections).id;
    return {
      id: `st${String(i).padStart(2, "0")}`,
      name: `Student ${i}`,
      classId: home.id,
      sectionId,
    };
  });
  const capacities = everySection
    .filter(() => r.chance(0.4))
    .map((s): [string, number] => [s.id, r.int(0, 4)]);
  return { classes, sitters, capacities };
}

writeFixture(
  "rollover_in_order",
  "legacy/src/rollover/plan.ts",
  (r) => ({ classes: world(r).classes }),
  (i) => inOrder(i.classes).map((c) => c.id),
);

writeFixture(
  "rollover_defaults",
  "legacy/src/rollover/plan.ts",
  (r) => {
    const w = world(r);
    return {
      type: r.pick(["school", "college", "university", "school", "coaching", ""]),
      classes: w.classes,
      sitters: w.sitters,
    };
  },
  (i) => {
    const classes = inOrder(i.classes);
    const units = repository.unitsOf(i.sitters, classes);
    return {
      units,
      defaults: [...defaultDestinations(i.type, classes, units).entries()],
    };
  },
);

const placeId = (r: Rng, w: World): string => r.pick([...w.classes.map((c) => c.id), "gone"]);
function destination(r: Rng, w: World): unknown {
  const roll = r.next();
  if (roll < 0.3) return { kind: "repeat" };
  if (roll < 0.45) return { kind: "graduate" };
  const classId = placeId(r, w);
  const home = w.classes.find((c) => c.id === classId);
  const sectionId = r.chance(0.4)
    ? null
    : home && home.sections.length > 0 && r.chance(0.85)
      ? r.pick(home.sections).id
      : r.pick(["s0", "s1", "nowhere"]);
  return { kind: "move", classId, sectionId };
}

function plan(r: Rng, w: World): unknown {
  const units = repository.unitsOf(w.sitters, inOrder(w.classes));
  const moves = units
    .filter(() => r.chance(0.9))
    .map((u) => ({ classId: u.classId, sectionId: u.sectionId, to: destination(r, w) }));
  if (r.chance(0.1) && units.length > 0) {
    const u = r.pick(units);
    moves.push({ classId: u.classId, sectionId: u.sectionId, to: destination(r, w) });
  }
  if (r.chance(0.05)) moves.push({ classId: "elsewhere", sectionId: null, to: { kind: "repeat" } });
  const exceptions = w.sitters
    .filter(() => r.chance(0.2))
    .map((s) => ({ studentId: s.id, action: r.pick(["repeat", "leave"]) }));
  if (r.chance(0.08)) exceptions.push({ studentId: "ghost", action: "leave" });
  return r.chance(0.04) ? { moves, exceptions: "no" } : { moves, exceptions };
}

writeFixture(
  "rollover_read_plan",
  "legacy/src/rollover/plan.ts",
  (r) => {
    const w = world(r);
    const body = plan(r, w) as { moves: unknown[]; exceptions: unknown };
    const roll = r.next();
    if (roll < 0.05) return { body: null };
    if (roll < 0.1) return { body: { moves: "x" } };
    if (roll < 0.15) return { body: { moves: [{ classId: 5, to: {} }] } };
    if (roll < 0.2) return { body: { moves: [{ classId: "c", to: { kind: "move" } }] } };
    if (roll < 0.25) return { body: { moves: [], exceptions: [{ studentId: "a", action: "x" }] } };
    return { body };
  },
  (i) => {
    const read = readPlan(i.body);
    return "error" in read
      ? { error: read.error }
      : {
          moves: [...read.plan.moves.entries()].toSorted(([a], [b]) =>
            a < b ? -1 : a > b ? 1 : 0,
          ),
          exceptions: [...read.plan.exceptions.entries()].toSorted(([a], [b]) =>
            a < b ? -1 : a > b ? 1 : 0,
          ),
        };
  },
);

const year = (id: string, name: string) => ({
  id,
  name,
  startDate: "2025-04-01",
  endDate: "2026-03-31",
  workspaceId: "w",
  status: "current",
});

await (async () => {
  const { writeFixtureAsync } = await import("../lib/emit.ts");
  await writeFixtureAsync(
    "rollover_resolve",
    "legacy/src/rollover/rollover.service.ts",
    (r) => {
      const w = world(r);
      return {
        state: {
          classes: inOrder(w.classes),
          capacities: w.capacities,
          sitters: w.sitters,
        },
        body: plan(r, w),
        drafts: r.pick([0, 0, 1, 2, 5]),
        yearName: r.pick(["2025-26", "Year {x}", "Past"]),
      };
    },
    async (i) => {
      const db = {
        select: () => {
          const link = {
            from: () => link,
            where: () => link,
            // A drizzle query is awaitable; this double has to be too.
            then: (resolve: (v: unknown[]) => unknown, reject: (e: unknown) => unknown) =>
              Promise.resolve([{ count: i.drafts }]).then(resolve, reject),
          };
          return link;
        },
      };
      const service = new RolloverService(null as never, db as never, repository) as unknown as {
        resolve(
          state: unknown,
          body: unknown,
        ): {
          problems: string[];
          units: Map<string, unknown>;
          results: Map<string, { sitter: { id: string }; result: unknown }>;
        };
        describe(state: unknown, resolved: unknown): Promise<Record<string, unknown>>;
      };
      const state = {
        type: "school",
        current: year("y1", i.yearName),
        target: year("y2", "Next"),
        classes: i.state.classes,
        capacities: new Map(i.state.capacities),
        sitters: i.state.sitters,
      };
      const resolved = service.resolve(state, i.body);
      const shown = await service.describe(state, resolved);
      return {
        problems: resolved.problems,
        results: [...resolved.results.values()].map((one) => ({
          id: one.sitter.id,
          result: one.result,
        })),
        preview: {
          units: shown.units,
          totals: shown.totals,
          warnings: shown.warnings,
          problems: shown.problems,
        },
      };
    },
    600,
  );
})();
