// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/notices-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/notices/dto/notices.dto.ts");

const pipe = requestValidation();
const BODIES = { notice: dto.NoticeBody, ids: dto.NoticeIdsBody } as const;
const QUERIES = { list: dto.NoticesQueryDto, reach: dto.ReachQueryDto } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const text =
  (max: number) =>
  (r: Rng): unknown =>
    r.pick([
      "",
      " ",
      "Sports day",
      "  padded  ",
      "x".repeat(max),
      "x".repeat(max + 1),
      "😀".repeat(max),
      "😀".repeat(max + 1),
      "a\u00a0b",
      "line\r\n\r\n\r\nbreak  ",
    ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const bool = (r: Rng): unknown => r.pick([true, false, "true", 1, 0, null, "yes"]);
const classes = (r: Rng): unknown =>
  r.pick([
    [ID],
    [],
    ["a", "b"],
    [ID, ID],
    Array.from({ length: 100 }, (_, i) => `c${i}`),
    Array.from({ length: 101 }, (_, i) => `c${i}`),
    "x",
    null,
    [1],
    [null],
    {},
    5,
    ["ok", 5],
  ]);
const ids = (r: Rng): unknown =>
  r.pick([
    [ID],
    [],
    ["x"],
    [ID, "nope"],
    Array.from({ length: 50 }, () => ID),
    Array.from({ length: 51 }, () => ID),
    "x",
    null,
    ID,
    [5],
    {},
    [ID.toUpperCase()],
  ]);
const date = (r: Rng): unknown =>
  r.pick(["2030-01-01", "", "x".repeat(40), "x".repeat(41), "2026-13-45", "2026-1-5", null, 5]);
const audience = (r: Rng): unknown =>
  r.pick(["all", "staff", "guardians", "", "everyone", "x".repeat(20), "x".repeat(21), null, 3]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  title: (r) =>
    r.pick([
      "Sports day",
      "",
      "  ",
      "x".repeat(120),
      "x".repeat(121),
      "😀".repeat(120),
      "😀".repeat(121),
      5,
      null,
    ]),
  body: (r) =>
    r.chance(0.25)
      ? r.pick(["x".repeat(50000), "x".repeat(50001), "😀".repeat(50000)])
      : text(5000)(r),
  audience,
  pinned: bool,
  requireAcknowledgement: bool,
  expiresOn: date,
  classIds: classes,
  publish: bool,
  status: (r) =>
    r.pick(["draft", "published", "expired", "", "x".repeat(20), "x".repeat(21), "other"]),
  sort: (r) => r.pick(["oldest", "newest", "", "x".repeat(40), "x".repeat(41)]),
  ids,
  state: (r) =>
    r.pick(["waiting", "read", "acknowledged", "earlier", "", "x", "Waiting", " read "]),
  q: (r) =>
    r.pick([
      "",
      " ",
      "ann",
      "  padded  ",
      "x".repeat(80),
      "x".repeat(81),
      "😀".repeat(80),
      "😀".repeat(81),
    ]),
  limit: (r) =>
    r.pick(["1", "200", "201", "0", "-1", "abc", "", " 5 ", "2.5", "1e1", "Infinity", "100"]),
  offset: (r) => r.pick(["0", "10", "-1", "abc", "", "1.5", "99999999999", " 7 "]),
  unknown: text(10),
};
const OF: Record<Name, readonly string[]> = {
  notice: [
    "title",
    "body",
    "audience",
    "pinned",
    "requireAcknowledgement",
    "expiresOn",
    "classIds",
    "publish",
    "unknown",
  ],
  ids: ["ids", "unknown"],
  list: ["status", "audience", "sort", "limit", "offset", "q", "unknown"],
  reach: ["state", "q", "limit", "offset", "unknown"],
};

const WANT = [
  "Keep the title under 120 characters.",
  "body must be shorter than or equal to 50000 characters",
  "audience must be shorter than or equal to 20 characters",
  "Say whether to pin it.",
  "Say whether to ask readers to confirm it.",
  "expiresOn must be shorter than or equal to 40 characters",
  "Choose {group.many} from the list.",
  "Choose fewer {group.many}.",
  "publish must be a boolean value",
  "status must be shorter than or equal to 20 characters",
  "sort must be shorter than or equal to 40 characters",
  "ids must contain no more than 50 elements",
  "each value in ids must be a UUID",
  "state must be one of the following values: waiting, read, acknowledged, earlier",
  "q must be shorter than or equal to 80 characters",
  "Search for at most 80 characters.",
  "The page size must be a whole number.",
  "The offset must be a whole number.",
  "limit must not be greater than 200",
  "limit must not be less than 1",
  "offset must not be less than 0",
  "Validation failed (object is expected)",
];
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];
const seen = new Map<string, number>();

await writeFixtureAsync(
  "notices_dto",
  "legacy/src/notices/dto/notices.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.6)) continue;
      const make = FIELDS[key] ?? text(10);
      body[key] = isQuery ? String(make(r) ?? "") : r.chance(0.12) ? odd(r) : make(r);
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
      seen.set("ok", (seen.get("ok") ?? 0) + 1);
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      const message = (e as Error).message;
      seen.set(message, (seen.get(message) ?? 0) + 1);
      return { err: message };
    }
  },
  1400,
);
const missing = WANT.filter((sentence) => !seen.has(sentence));
console.log(
  [...seen.entries()]
    .toSorted((a, b) => b[1] - a[1])
    .map(([k, n]) => `${n}\t${k}`)
    .join("\n"),
);
if (!seen.has("ok")) throw new Error("no passing body in the fixture");
if (missing.length > 0)
  throw new Error(`sentences the fixture never produced:\n${missing.join("\n")}`);
