// The forms rules against the real legacy functions in `packages/shared/src/forms` and the API's
// own `readQuestions`: what a form may ask, what is fit to send, what an answer must look like,
// the totals, and where each recipient stands.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const shared = await import("../../../web/src/lib/domain/forms/index.ts");
const { readQuestions } = await import("../legacy/src/forms/form-questions.ts");

const {
  formProblems,
  publishProblems,
  asksConsent,
  normalizeQuestion,
  answerProblems,
  cleanAnswers,
  answerText,
  summarise,
  recipientState,
} = shared;
const TYPES = ["text", "longText", "number", "choice", "multi", "date", "yesNo", "rating"] as const;
const KINDS = ["form", "survey", "poll", "consent"] as const;
const LEGACY = "packages/shared/src/forms/{rules,answers}.ts";

const long = (n: number) => "x".repeat(n);
const NAMES = [
  "Trip",
  "  Trip  ",
  "",
  "   ",
  long(120),
  long(121),
  ` ${long(120)} `,
  "😀".repeat(60),
  "😀".repeat(61),
];
const TEXTS = [
  "",
  "To plan the trip",
  "short",
  long(300),
  long(301),
  long(1000),
  long(1001),
  long(2000),
  long(2001),
  "   ",
  "  ten chars  ",
];
const IDS = [
  "abc",
  "abcd1234",
  "ab",
  "ABC",
  "a-b-c",
  "abcdefghijklmnop",
  "abcdefghijklmnopq",
  "q0001",
  "q0001",
  "size0001",
  "x y z",
  "",
];
const OPTIONS = [
  ["S", "M", "L"],
  ["S", "s", "M"],
  ["", " "],
  ["A"],
  [],
  ["  Red  ", "red", "Blue   sky"],
  Array.from({ length: 21 }, (_, i) => `o${i}`),
  [long(100), long(101)],
  ["😀".repeat(50), "😀".repeat(51)],
];

function question(r: Rng): Record<string, unknown> {
  const type = r.pick(TYPES);
  return {
    id: r.chance(0.8) ? `q${r.int(1, 9)}000${r.int(0, 9)}` : r.pick(IDS),
    type,
    label: r.pick([
      "Shirt size",
      "",
      "  ",
      long(200),
      long(201),
      "😀".repeat(100),
      "😀".repeat(101),
      "Anything else?",
    ]),
    why: r.pick(["To order sizes", "", "ab", "abc", long(200), long(201), "   "]),
    help: r.pick(["", "A hint", long(300), long(301)]),
    required: r.chance(0.5),
    sensitive: r.chance(0.2),
    options:
      type === "choice" || type === "multi" ? [...r.pick(OPTIONS)] : r.chance(0.2) ? ["x"] : [],
    min: type === "number" && r.chance(0.6) ? r.pick([0, 1, 5, 10, -3]) : null,
    max: type === "number" && r.chance(0.6) ? r.pick([0, 1, 5, 10, -3]) : null,
  };
}

function formInput(r: Rng): Record<string, unknown> {
  const count = r.pick([0, 0, 1, 1, 2, 3, 5, 31]);
  const allClasses = r.chance(0.7);
  return {
    name: r.pick(NAMES),
    description: r.pick(TEXTS),
    kind: r.pick(KINDS),
    purpose: r.pick(TEXTS),
    anonymous: r.chance(0.3),
    allowChange: r.chance(0.5),
    consentText: r.pick(TEXTS),
    retentionDays: r.pick([365, 1, 0, -1, 3650, 3651, 90, 99999]),
    closesOn: r.chance(0.7)
      ? null
      : r.pick(["2026-12-01", "2026-13-45", "26-1-1", "2026-12-01T00:00", "abcd-ef-gh", ""]),
    allClasses,
    classIds: allClasses ? [] : Array.from({ length: r.pick([0, 1, 3, 101]) }, (_, i) => `c${i}`),
    reviewerIds: Array.from({ length: r.pick([0, 0, 1, 20, 21]) }, (_, i) => `m${i}`),
    questions: Array.from({ length: count }, () => normalizeQuestion(question(r) as never)),
  };
}

writeFixture(
  "forms_problems",
  LEGACY,
  (r) => {
    const input = formInput(r);
    // Half of the inputs are made fit to keep, so the publish rules are reached.
    if (r.chance(0.5)) {
      Object.assign(input, {
        name: "Trip",
        retentionDays: 365,
        closesOn: null,
        allClasses: true,
        classIds: [],
        reviewerIds: [],
        description: "",
        purpose: r.pick(TEXTS.slice(0, 3)),
        consentText: r.pick(["", "We keep this for the trip.", "   "]),
      });
      const qs = (input.questions as Record<string, unknown>[]).slice(0, 4).map((q, i) =>
        Object.assign({}, q, {
          id: `q000${i}`,
          label: r.pick(["Size", ""]),
          why: r.pick(["To order", "ab"]),
          options: q.type === "choice" || q.type === "multi" ? r.pick(OPTIONS.slice(0, 5)) : [],
        }),
      );
      input.questions = qs;
    }
    return input;
  },
  (input) => ({
    problems: formProblems(input as never),
    publish: publishProblems(input as never),
    asks: asksConsent(input as never),
  }),
  600,
);

function rawQuestion(r: Rng): unknown {
  const kind = r.int(0, 9);
  if (kind === 0) return r.pick([null, "text", 5, [], true]);
  const q = question(r);
  const out: Record<string, unknown> = { ...q };
  if (r.chance(0.1)) out.type = r.pick(["nonsense", "", 5, null, "TEXT"]);
  if (r.chance(0.1)) out.id = r.pick([5, null, undefined]);
  if (r.chance(0.1)) out.required = r.pick(["true", 1, null]);
  if (r.chance(0.1)) out.options = r.pick(["S,M", null, ["S", 5, null, "M"]]);
  if (r.chance(0.1)) out.min = r.pick(["5", null, undefined, 1e308, -0.5]);
  if (r.chance(0.1)) out.extra = "dropped";
  return out;
}
writeFixture(
  "forms_read_questions",
  "legacy/src/forms/form-questions.ts",
  (r) => ({ raw: Array.from({ length: r.pick([0, 1, 2, 3, 30, 31, 40]) }, () => rawQuestion(r)) }),
  (input) => {
    try {
      return { ok: readQuestions(input.raw as never) };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  400,
);

// `big` allows 1e21: it makes a good message for a bound, but a sum of such numbers prints digits the
// Rust JSON reader (which does not round-trip floats exactly) reads one ulp off, so totals avoid it.
function answerFor(r: Rng, q: Record<string, unknown>, big = true): unknown {
  const options = q.options as string[];
  switch (q.type) {
    case "text":
      return r.pick([
        "Hello",
        "  Hi  ",
        "",
        "   ",
        long(300),
        long(301),
        "😀".repeat(150),
        "😀".repeat(151),
        5,
        true,
        null,
        ["a"],
      ]);
    case "longText":
      return r.pick(["Long", long(2000), long(2001), "", 7, {}]);
    case "number":
      return r.pick([
        0,
        1,
        5,
        10,
        11,
        -4,
        2.5,
        big ? 1e21 : 7,
        big ? -1e21 : -7,
        "5",
        "",
        null,
        true,
        1e-7,
        123456789.125,
      ]);
    case "choice":
      return r.pick([...options, "XL", "", 5, null, ["S"]]);
    case "multi":
      return r.pick([
        [],
        options.slice(0, 2),
        [...options.slice(0, 1), ...options.slice(0, 1)],
        ["XL"],
        "S",
        [5],
        null,
        options,
      ]);
    case "date":
      return r.pick(["2026-11-06", "2026-02-30", "26-11-06", "", 5, null]);
    case "yesNo":
      return r.pick([true, false, "yes", 1, null]);
    case "rating":
      return r.pick([1, 2, 3, 4, 5, 0, 6, 2.5, "3", null, 3.0]);
    default:
      return null;
  }
}
function answersFor(r: Rng, qs: Record<string, unknown>[]): unknown {
  if (r.chance(0.06)) return r.pick([null, [], "x", 5, true]);
  const out: Record<string, unknown> = {};
  for (const q of qs)
    if (r.chance(0.8))
      out[q.id as string] = r.chance(0.65) ? answerFor(r, q) : r.pick(["ok", 3, true]);
  if (r.chance(0.12)) out.stray = "x";
  return out;
}
function questionsFor(r: Rng): Record<string, unknown>[] {
  return Array.from({ length: r.int(1, 4) }, (_, i) => {
    const q = normalizeQuestion(question(r) as never) as unknown as Record<string, unknown>;
    return {
      ...q,
      id: `q000${i}`,
      options:
        q.type === "choice" || q.type === "multi"
          ? r.chance(0.8)
            ? ["S", "M", "L"]
            : q.options
          : [],
      min: q.type === "number" ? r.pick([null, 0, 5]) : null,
      max: q.type === "number" ? r.pick([null, 5, 10, 1e21]) : null,
    };
  });
}

writeFixture(
  "forms_answers",
  LEGACY,
  (r) => {
    const questions = questionsFor(r);
    return { questions, answers: answersFor(r, questions) };
  },
  (input) => {
    const questions = input.questions as never[];
    const problems = answerProblems(questions, input.answers);
    const given = input.answers as Record<string, never>;
    const isObject = typeof given === "object" && given !== null && !Array.isArray(given);
    return {
      problems,
      cleaned: isObject ? cleanAnswers(questions, given) : null,
      texts: isObject
        ? (questions as { id: string }[]).map((q) => answerText(q as never, given[q.id]))
        : null,
    };
  },
  800,
);

writeFixture(
  "forms_summary",
  "packages/shared/src/forms/answers.ts#summarise",
  (r) => {
    const questions = questionsFor(r);
    const responses = Array.from({ length: r.pick([0, 1, 2, 3, 6, 9]) }, () => {
      const out: Record<string, unknown> = {};
      for (const q of questions) {
        const v = answerFor(r, q, false);
        if (r.chance(0.75) && v !== undefined) out[q.id as string] = v;
      }
      return out;
    });
    return { questions, responses };
  },
  (input) => ({ totals: summarise(input.questions as never[], input.responses as never[]) }),
  400,
);

writeFixture(
  "forms_state",
  "packages/shared/src/forms/answers.ts#recipientState",
  (r) => ({
    asksConsent: r.chance(0.6),
    anonymous: r.chance(0.3),
    consentVersion: r.pick([0, 1, 2, 3]),
    responded: r.chance(0.6),
    response: r.chance(0.7)
      ? { version: r.pick([0, 1, 2, 3]), consent: r.pick([null, "given", "declined", "withdrawn"]) }
      : null,
  }),
  (input) => ({ state: recipientState(input as never) }),
);
