// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/questions-dto.ts`): the
// legacy request classes are decorated, and tsx reads the decorator settings from the working directory.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/questions/dto/questions.dto.ts");

const pipe = requestValidation();
const BODIES = {
  question: dto.QuestionBody,
  fields: dto.QuestionFieldsBody,
  return: dto.ReturnBody,
  blueprint: dto.BlueprintBody,
  blueprintFields: dto.BlueprintFieldsBody,
  draw: dto.DrawBody,
} as const;
const QUERIES = {
  questionQuery: dto.QuestionQueryDto,
  subjectQuery: dto.BlueprintQueryDto,
  keyQuery: dto.DrawQueryDto,
  papersQuery: dto.PaperListQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const UUID2 = "3f2c1a9e-0000-4000-8000-000000000002";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  What is 2 + 2?  ",
    "algebra",
    "a\u00a0b",
    "\u2028x\u2028",
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(60),
    "x".repeat(61),
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(200),
    "x".repeat(201),
    "x".repeat(500),
    "x".repeat(501),
    "x".repeat(2000),
    "x".repeat(2001),
    "😀".repeat(40),
    "😀".repeat(41),
    "😀".repeat(500),
    "😀".repeat(501),
    "easy",
    "medium",
    "hard",
    "Hard",
    "active",
    "retired",
    "review",
    "mine",
    "true",
    "false",
    UUID,
    UUID.toUpperCase(),
    "not-a-uuid",
  ]);
const whole = (r: Rng): unknown =>
  r.pick([
    1,
    2,
    5,
    20,
    21,
    0,
    -1,
    "3",
    " 3 ",
    "abc",
    2.5,
    "2.5",
    "",
    null,
    true,
    [],
    {},
    100,
    101,
    "100",
    "1e1",
    2 ** 40,
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const pageText = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "0",
    "1",
    "25",
    "200",
    "201",
    "-1",
    "2.5",
    "abc",
    "1e2",
    "0x10",
    " 7 ",
    "Infinity",
  ]);
const uuids = (r: Rng): unknown => (r.chance(0.92) ? UUID : texts(r));
const diff = (r: Rng): unknown => r.pick(["easy", "medium", "hard", "Hard", "", null, 1, "x"]);

const option = (r: Rng): unknown => {
  if (r.chance(0.08)) return r.pick([null, 5, "x", [], true]);
  const o: Record<string, unknown> = {};
  if (r.chance(0.3)) o.id = r.chance(0.6) ? UUID2 : r.pick(["", "x", 5, null, UUID]);
  if (r.chance(0.9)) o.text = r.chance(0.7) ? r.pick(["A", "  B  ", "Option"]) : texts(r);
  if (r.chance(0.9)) o.correct = r.chance(0.85) ? r.chance(0.3) : r.pick(["true", 1, null, "x"]);
  return o;
};
const options = (r: Rng): unknown => {
  if (r.chance(0.12)) return r.pick([null, "x", 5, {}, true]);
  return Array.from({ length: r.pick([0, 1, 2, 3, 4, 6, 7]) }, () => option(r));
};
const tags = (r: Rng): unknown => {
  if (r.chance(0.1)) return r.pick([null, "algebra", 5, {}, true]);
  return Array.from({ length: r.pick([0, 1, 2, 3, 8, 16, 17]) }, () =>
    r.chance(0.7)
      ? r.pick(["algebra", " Fractions ", "ratio"])
      : r.pick(Array.from({ length: 6 }, () => texts(r)).concat([5 as never])),
  );
};
const rule = (r: Rng): unknown => {
  if (r.chance(0.08)) return r.pick([null, 5, "x", [], true]);
  const o: Record<string, unknown> = {};
  if (r.chance(0.9))
    o.tag = r.chance(0.3) ? null : r.chance(0.7) ? r.pick(["algebra", " ALGEBRA "]) : texts(r);
  if (r.chance(0.9)) o.difficulty = r.chance(0.3) ? null : diff(r);
  if (r.chance(0.9)) o.count = whole(r);
  return o;
};
const rules = (r: Rng): unknown => {
  if (r.chance(0.12)) return r.pick([null, "x", 5, {}, true]);
  return Array.from({ length: r.pick([0, 1, 2, 3, 20, 21]) }, () => rule(r));
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  subjectId: uuids,
  stem: texts,
  explanation: texts,
  difficulty: diff,
  tags,
  marks: whole,
  options,
  note: texts,
  name: texts,
  rules,
  seed: texts,
  paperId: uuids,
  key: texts,
  unknown: texts,
};
const OF: Record<Name, readonly string[]> = {
  question: [
    "subjectId",
    "stem",
    "explanation",
    "difficulty",
    "tags",
    "marks",
    "options",
    "unknown",
  ],
  fields: ["stem", "explanation", "difficulty", "tags", "marks", "options", "unknown"],
  return: ["note", "unknown"],
  blueprint: ["subjectId", "name", "rules", "unknown"],
  blueprintFields: ["name", "rules", "unknown"],
  draw: ["name", "seed", "paperId", "unknown"],
  questionQuery: [
    "subjectId",
    "status",
    "difficulty",
    "tag",
    "q",
    "show",
    "limit",
    "offset",
    "unknown",
  ],
  subjectQuery: ["subjectId", "unknown"],
  keyQuery: ["key", "unknown"],
  papersQuery: ["subjectId", "limit", "offset", "unknown"],
};

// Valid values are favoured so a body gets past its first field often enough to test the rest.
const GOOD: Record<string, (r: Rng) => unknown> = {
  subjectId: () => UUID,
  stem: (r) => r.pick(["What is 2 + 2?", "  Pick one  "]),
  explanation: (r) => r.pick(["", "Because", "  padded  "]),
  difficulty: (r) => r.pick(["easy", "medium", "hard"]),
  tags: (r) =>
    Array.from({ length: r.pick([0, 1, 2, 3, 17]) }, (_, at) =>
      r.pick(["algebra", " Fractions ", "ratio", `t${at}`]),
    ),
  marks: (r) => r.pick([1, 2, "3", 20]),
  options: (r) =>
    Array.from({ length: r.int(1, 4) }, (_, at) => ({
      ...(r.chance(0.3) ? { id: UUID2 } : {}),
      text: r.pick(["A", "  B  ", `Choice ${at}`]),
      correct: at === 0,
    })),
  note: () => "Fix the wording",
  difficultyNever: () => "x",
  name: (r) => r.pick(["Term paper", "  Quiz  "]),
  rules: (r) =>
    Array.from({ length: r.int(1, 3) }, () => ({
      tag: r.chance(0.3) ? null : "algebra",
      difficulty: r.chance(0.3) ? null : "easy",
      count: r.int(1, 5),
    })),
  paperId: () => UUID,
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

const GOOD_QUERY: Record<string, (r: Rng) => unknown> = {
  subjectId: () => UUID,
  status: (r) => r.pick(["active", "retired"]),
  difficulty: (r) => r.pick(["easy", "medium", "hard"]),
  tag: () => "  algebra ",
  q: () => " fractions ",
  show: (r) => r.pick(["review", "mine"]),
  limit: (r) => r.pick(["1", "25", "200"]),
  offset: (r) => r.pick(["0", "10"]),
  key: () => "true",
};

function flawedQuery(r: Rng, name: Name): Record<string, unknown> {
  const body: Record<string, unknown> = {};
  for (const key of OF[name]) if (GOOD_QUERY[key] && r.chance(0.7)) body[key] = GOOD_QUERY[key](r);
  const key = r.pick(OF[name].filter((k) => k !== "unknown"));
  if (r.chance(0.7)) body[key] = key === "limit" || key === "offset" ? pageText(r) : texts(r);
  if (r.chance(0.1)) body.unknown = texts(r);
  return body;
}

// One thing is wrong with an otherwise good body, so every sentence a field can say is reached and
// the fields after the wrong one are still judged.
const FLAWS: Record<string, (r: Rng) => unknown> = {
  name: (r) =>
    r.pick(["", " ", "x".repeat(120), "x".repeat(121), "😀".repeat(121), 5, null, undefined]),
  note: (r) => r.pick(["", " ", "x".repeat(500), "x".repeat(501), 5, null, undefined]),
  seed: (r) => r.pick(["x".repeat(60), "x".repeat(61), " ", "", 5, null]),
  stem: (r) => r.pick(["", "x".repeat(2000), "x".repeat(2001), 5, null, undefined]),
  explanation: (r) => r.pick(["x".repeat(2000), "x".repeat(2001), 5, null, undefined]),
  marks: (r) =>
    r.pick([0, 21, 2.5, "2.5", 1.5, "3.7", 19.5, "abc", null, undefined, true, "20", 20, -1]),
  difficulty: diff,
  subjectId: (r) => r.pick(["", "x", UUID.toUpperCase(), 5, null, undefined]),
  paperId: (r) => r.pick(["", "x", 5, null, UUID.toUpperCase()]),
  tags: (r) =>
    r.pick([
      ["x".repeat(40)],
      ["x".repeat(41)],
      [5],
      "algebra",
      null,
      undefined,
      Array(16).fill("a"),
      Array(17).fill("a"),
    ]),
};

function flawed(r: Rng, name: Name): Record<string, unknown> {
  const body: Record<string, unknown> = {};
  for (const key of OF[name]) if (GOOD[key]) body[key] = GOOD[key](r);
  const keys = OF[name].filter((key) => key !== "unknown");
  // The nested bodies are where the most sentences are, so they are chosen more often.
  const nested = keys.filter((key) => key === "options" || key === "rules");
  const key = r.pick(r.chance(0.5) && nested.length > 0 ? nested : keys);
  if (key === "options" && Array.isArray(body.options) && body.options.length > 0) {
    const at = r.int(0, body.options.length - 1);
    const mine = { ...(body.options[at] as Record<string, unknown>) };
    const field = r.pick(["id", "text", "correct"]);
    mine[field] =
      field === "id"
        ? r.pick(["", "x", 5, null, UUID.toUpperCase(), UUID])
        : field === "text"
          ? r.pick(["", "x".repeat(500), "x".repeat(501), "😀".repeat(251), 5, null, undefined])
          : r.pick(["true", 1, null, undefined, false]);
    body.options = body.options.map((o, i) => (i === at ? mine : o));
    if (r.chance(0.2))
      body.options = [
        ...(body.options as unknown[]),
        ...Array.from({ length: 6 }, () => ({ text: "z", correct: false })),
      ];
  } else if (key === "rules" && Array.isArray(body.rules) && body.rules.length > 0) {
    const at = r.int(0, body.rules.length - 1);
    const mine = { ...(body.rules[at] as Record<string, unknown>) };
    const field = r.pick(["tag", "difficulty", "count"]);
    mine[field] =
      field === "tag"
        ? r.pick(["x".repeat(40), "x".repeat(41), 5, undefined, "", " "])
        : field === "difficulty"
          ? r.pick(["x", 5, undefined, "Hard", null])
          : whole(r);
    body.rules = body.rules.map((o, i) => (i === at ? mine : o));
    if (r.chance(0.15))
      body.rules = Array.from({ length: r.pick([20, 21]) }, () => ({
        tag: null,
        difficulty: null,
        count: 1,
      }));
  } else if (r.chance(0.9) && FLAWS[key]) {
    body[key] = FLAWS[key](r);
  } else {
    body[key] = (FIELDS[key] ?? texts)(r);
  }
  if (r.chance(0.1)) body.unknown = texts(r);
  return body;
}

await writeFixtureAsync(
  "questions_dto",
  "legacy/src/questions/dto/questions.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    if (!isQuery && r.chance(0.5)) return { dto: name, body: flawed(r, name) };
    if (isQuery && r.chance(0.5)) return { dto: name, body: flawedQuery(r, name) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.65)) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : key === "subjectId"
              ? r.chance(0.6)
                ? UUID
                : texts(r)
              : texts(r);
      } else {
        const make = r.chance(0.8) && GOOD[key] ? GOOD[key] : (FIELDS[key] ?? texts);
        body[key] = r.chance(0.08) ? odd(r) : make(r);
      }
    }
    return { dto: name, body };
  },
  async (input) => {
    const isQuery = input.dto in QUERIES;
    const metatype = isQuery
      ? QUERIES[input.dto as keyof typeof QUERIES]
      : BODIES[input.dto as keyof typeof BODIES];
    try {
      const value = await pipe.transform(input.body, {
        type: isQuery ? "query" : "body",
        metatype,
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  1500,
);
