import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const shared = await import("../../../web/src/lib/domain/questions/questions.ts");
const { drawPaper } = await import("../legacy/src/questions/draw.ts");

const TAGS = [
  "algebra",
  " Algebra ",
  "ALGEBRA",
  "geometry",
  "Fractions  1",
  "fractions 1",
  "",
  "   ",
  "x".repeat(40),
  "x".repeat(41),
  " " + "x".repeat(40) + " ",
  "😀".repeat(20),
  "😀".repeat(21),
  "a\u00a0b",
  "a\tb",
  "ratio",
  "trig",
];
const TEXTS = [
  "",
  " ",
  "What is 2 + 2?",
  "  Pick one  ",
  "x".repeat(500),
  "x".repeat(501),
  "x".repeat(2000),
  "x".repeat(2001),
  "😀".repeat(1000),
  "😀".repeat(1001),
  "Same",
  "same",
  " SAME ",
  "Sa  me",
  "Sa me",
  "\u00a0",
];
const DIFFS = ["easy", "medium", "hard"] as const;

const tags = (r: Rng): string[] =>
  Array.from({ length: r.pick([0, 1, 2, 3, 5, 8, 9, 12]) }, (_, at) =>
    r.chance(0.3) ? `tag ${at}` : r.pick(TAGS),
  );

function option(r: Rng) {
  return {
    text: r.chance(0.6) ? r.pick(["A", "B", "C", "D", "E", "F", "G"]) : r.pick(TEXTS),
    correct: r.chance(0.3),
  };
}

function fields(r: Rng) {
  const options = Array.from({ length: r.pick([0, 1, 2, 3, 4, 6, 7]) }, () => option(r));
  if (r.chance(0.6) && options.length > 0) {
    options.forEach((o, at) => {
      o.text = `Choice ${at}`;
      o.correct = at === 0;
    });
  }
  return {
    stem: r.pick(TEXTS),
    explanation: r.pick(TEXTS),
    difficulty: r.pick(DIFFS),
    tags: tags(r),
    marks: r.pick([-1, 0, 1, 2, 5, 20, 21, 100]),
    options,
  };
}

const rule = (r: Rng) => ({
  tag: r.chance(0.4) ? null : r.pick(["algebra", " ALGEBRA ", "geometry", "ratio", "trig", "none"]),
  difficulty: r.chance(0.5) ? null : r.pick(DIFFS),
  count: r.pick([-1, 0, 1, 1, 2, 2, 3, 5, 100, 101]),
});

const hex = (r: Rng, n: number): string =>
  Array.from({ length: n }, () => r.int(0, 15).toString(16)).join("");
const uuid = (r: Rng): string =>
  `${hex(r, 8)}-${hex(r, 4)}-4${hex(r, 3)}-8${hex(r, 3)}-${hex(r, 12)}`;

function pool(r: Rng) {
  const size = r.pick([0, 3, 10, 15, 25, 40, 40]);
  const seen = new Set<string>();
  return Array.from({ length: size }, (_, at) => {
    let questionId = uuid(r);
    while (seen.has(questionId)) questionId = uuid(r);
    seen.add(questionId);
    return {
      questionId,
      versionId: `v-${at}`,
      version: r.int(1, 4),
      tags: Array.from({ length: r.int(0, 2) }, () =>
        r.pick(["algebra", "geometry", "ratio", "trig"]),
      ),
      difficulty: r.pick(DIFFS),
      marks: r.int(1, 20),
    };
  });
}

const SEEDS = [
  "",
  "a",
  "seed",
  "abc123",
  "😀",
  "deadbeef",
  "ünïcödé",
  "x".repeat(60),
  "42",
  "Seed",
];

type Op = "tags" | "problems" | "blueprint" | "meets" | "draw";

writeFixture(
  "questions_rules",
  "packages/shared/src/questions/questions.ts + legacy/src/questions/draw.ts",
  (r) => {
    const op = r.pick<Op>([
      "tags",
      "problems",
      "problems",
      "blueprint",
      "meets",
      "draw",
      "draw",
      "draw",
      "draw",
    ]);
    if (op === "tags") return { op, tags: tags(r) };
    if (op === "problems") return { op, fields: fields(r) };
    if (op === "blueprint") {
      const valid = r.chance(0.5);
      return {
        op,
        rules: Array.from({ length: r.pick([0, 1, 2, 5, 20, 21, 21]) }, () => ({
          ...rule(r),
          ...(valid ? { count: r.int(1, 100) } : {}),
        })),
      };
    }
    if (op === "meets")
      return {
        op,
        question: {
          tags: Array.from({ length: r.int(0, 2) }, () => r.pick(["algebra", "geometry"])),
          difficulty: r.pick(DIFFS),
        },
        rule: rule(r),
      };
    const rules = Array.from({ length: r.pick([1, 1, 2, 3, 4]) }, () => ({
      ...rule(r),
      count: r.pick([1, 1, 1, 2, 2, 3, 6]),
    }));
    return { op, pool: pool(r), rules, seed: r.pick(SEEDS) };
  },
  (i: Record<string, any>) => {
    switch (i.op) {
      case "tags":
        return shared.normalizeTags(i.tags);
      case "problems":
        return shared.questionProblems(i.fields);
      case "blueprint":
        return shared.blueprintProblems(i.rules);
      case "meets":
        return shared.meetsRule(i.question, i.rule);
      default: {
        const drawn = drawPaper(i.pool, i.rules, i.seed);
        return { picked: drawn.picked.map((p) => p.versionId), shortfalls: drawn.shortfalls };
      }
    }
  },
);
