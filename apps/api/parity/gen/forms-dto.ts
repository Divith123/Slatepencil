// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/forms-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { PageQueryDto } = await import("../legacy/src/shared/dto/shared.dto.ts");
const dto = await import("../legacy/src/forms/dto/forms.dto.ts");

const pipe = requestValidation();
const BODIES = { form: dto.FormBody, answer: dto.AnswerBody } as const;
const QUERIES = {
  forms: dto.FormQueryDto,
  recipients: dto.RecipientQueryDto,
  page: PageQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const long = (n: number) => "x".repeat(n);
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Trip  ",
    long(240),
    long(241),
    long(2000),
    long(2001),
    long(600),
    long(601),
    long(4000),
    long(4001),
    long(80),
    long(81),
    "😀".repeat(120),
    "😀".repeat(121),
    "form",
    "survey",
    "poll",
    "consent",
    "Form",
    "draft",
    "open",
    "closed",
    "waiting",
    "erased",
    "nonsense",
    "2026-12-01",
    "2026-13-45",
    "2026-1-1",
  ]);
const odd = (r: Rng): unknown =>
  r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1], "true"]);
const numbers = (r: Rng): unknown =>
  r.pick([
    "3",
    "abc",
    3.5,
    "3.5",
    true,
    "",
    " ",
    null,
    [],
    [2],
    {},
    0,
    1,
    365,
    3650,
    3651,
    -1,
    " 90 ",
    "1e2",
    "Infinity",
  ]);
const uuids =
  (n: number) =>
  (r: Rng): unknown => {
    const pick = r.int(0, 6);
    if (pick === 0) return [];
    if (pick === 1) return Array.from({ length: n + 1 }, () => UUID);
    if (pick === 2) return [UUID, "nope"];
    if (pick === 3) return UUID;
    if (pick === 4) return r.pick([null, "x", 5, {}]);
    return Array.from({ length: r.int(1, 3) }, () => (r.chance(0.9) ? UUID : UUID.toUpperCase()));
  };
const questions = (r: Rng): unknown => {
  const pick = r.int(0, 6);
  if (pick === 0) return [];
  if (pick === 1) return Array.from({ length: 61 }, () => ({}));
  if (pick === 2) return [{ id: "a" }, "text"];
  if (pick === 3) return { id: "a" };
  if (pick === 4) return r.pick([null, "x", 5]);
  return Array.from({ length: r.int(1, 3) }, () => ({ id: "q0001", type: "text", label: "Size" }));
};
const GOOD: Record<string, unknown> = {
  name: "Trip",
  description: "A trip",
  kind: "survey",
  purpose: "To plan",
  anonymous: false,
  allowChange: true,
  consentText: "We keep this",
  retentionDays: 90,
  closesOn: "2026-12-01",
  allClasses: true,
  classIds: [UUID],
  reviewerIds: [UUID],
  questions: [{ id: "q0001", type: "text" }],
  status: "open",
  state: "waiting",
  q: "trip",
  limit: "25",
  offset: "0",
};
const FIELDS: Record<string, (r: Rng) => unknown> = {
  name: texts,
  description: texts,
  kind: texts,
  purpose: texts,
  consentText: texts,
  anonymous: odd,
  allowChange: odd,
  allClasses: odd,
  retentionDays: numbers,
  closesOn: (r) =>
    r.pick([null, "2026-12-01", "2026-13-45", "26-12-01", 5, "", " 2026-12-01", "2026-12-01\n"]),
  classIds: uuids(200),
  reviewerIds: uuids(40),
  questions,
  answers: (r) => r.pick([{}, { q1: "a" }, [], null, "x", 5, { nested: { a: 1 } }]),
  consent: (r) => r.pick([true, false, null, "true", 1, 0, "", undefined]),
  status: texts,
  state: texts,
  q: texts,
};
const OF: Record<Name, readonly string[]> = {
  form: [
    "name",
    "description",
    "kind",
    "purpose",
    "anonymous",
    "allowChange",
    "consentText",
    "retentionDays",
    "closesOn",
    "allClasses",
    "classIds",
    "reviewerIds",
    "questions",
    "unknown",
  ],
  answer: ["answers", "consent", "unknown"],
  forms: ["status", "kind", "q", "limit", "offset", "unknown"],
  recipients: ["state", "q", "limit", "offset", "unknown"],
  page: ["limit", "offset", "unknown"],
};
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

await writeFixtureAsync(
  "forms_dto",
  "legacy/src/forms/dto/forms.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04))
      return { dto: name, body: r.pick([null, undefined, [], [1], "x", 5, true]) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!(name === "answer" && key === "answers" ? r.chance(0.9) : r.chance(0.5))) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : r.chance(0.65) && key in GOOD
              ? GOOD[key]
              : texts(r);
      } else if (r.chance(0.6) && key in GOOD) {
        body[key] = key === "answers" ? { q1: "a" } : GOOD[key];
      } else {
        body[key] = r.chance(0.08) ? odd(r) : (FIELDS[key] ?? texts)(r);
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
