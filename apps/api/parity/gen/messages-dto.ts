// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/messages-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/messages/dto/messages.dto.ts");

const pipe = requestValidation();
const BODIES = {
  reply: dto.ReplyBody,
  start: dto.StartBody,
  portalReply: dto.PortalReplyBody,
  portalStart: dto.PortalStartBody,
  participants: dto.ParticipantsBody,
} as const;
const QUERIES = { list: dto.ConversationQueryDto } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const bool = (r: Rng): unknown => r.pick([true, false, "true", 1, 0, null, "yes"]);
const body = (r: Rng): unknown =>
  r.pick([
    "Hello",
    "",
    "   ",
    "  padded  ",
    "x".repeat(5000),
    "x".repeat(10000),
    "x".repeat(10001),
    "😀".repeat(10000),
    "😀".repeat(10001),
    "a\nb",
    5,
    null,
  ]);
const subject = (r: Rng): unknown =>
  r.pick([
    "Trip",
    "",
    " ",
    "  padded  ",
    "x".repeat(120),
    "x".repeat(240),
    "x".repeat(241),
    "😀".repeat(240),
    "😀".repeat(241),
    5,
    null,
  ]);
const members = (r: Rng): unknown =>
  r.pick([
    ["m1"],
    [],
    ["m1", "m1"],
    Array.from({ length: 40 }, (_, i) => `m${i}`),
    Array.from({ length: 41 }, (_, i) => `m${i}`),
    ["x".repeat(80)],
    ["x".repeat(81)],
    [5],
    [null],
    "m1",
    null,
    {},
    ["😀".repeat(80)],
    ["😀".repeat(81)],
  ]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  body,
  subject,
  urgent: bool,
  needsAcknowledgement: bool,
  studentId: (r) => r.pick([ID, "nope", "", ID.toUpperCase(), 5, null]),
  childId: (r) => r.pick([ID, "nope", "", 5, null]),
  memberIds: members,
  scope: (r) => r.pick(["mine", "unassigned", "all", "", "other", "Mine"]),
  status: (r) => r.pick(["open", "closed", "", "other", "OPEN"]),
  unread: (r) => r.pick(["1", "0", "", "true"]),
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
  limit: (r) => r.pick(["1", "200", "201", "0", "-1", "abc", "", " 5 ", "2.5", "100"]),
  offset: (r) => r.pick(["0", "10", "-1", "abc", "", "1.5", " 7 "]),
  unknown: (r) => r.pick(["x", 5, null]),
};
const OF: Record<Name, readonly string[]> = {
  reply: ["body", "urgent", "needsAcknowledgement", "unknown"],
  start: ["studentId", "subject", "body", "urgent", "needsAcknowledgement", "unknown"],
  portalReply: ["body", "urgent", "unknown"],
  portalStart: ["childId", "subject", "body", "unknown"],
  participants: ["memberIds", "unknown"],
  list: ["scope", "status", "unread", "q", "limit", "offset", "unknown"],
};
const WANT = [
  "Choose {a person}.",
  "Choose your child.",
  "body must be shorter than or equal to 10000 characters",
  "subject must be shorter than or equal to 240 characters",
  "urgent must be a boolean value",
  "needsAcknowledgement must be a boolean value",
  "memberIds must contain no more than 40 elements",
  "each value in memberIds must be shorter than or equal to 80 characters",
  "scope must be one of the following values: mine, unassigned, all",
  "status must be one of the following values: open, closed",
  "unread must be one of the following values: 1",
  "q must be shorter than or equal to 80 characters",
  "The page size must be a whole number.",
  "The offset must be a whole number.",
  "limit must not be greater than 200",
  "offset must not be less than 0",
];
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];
const seen = new Map<string, number>();

await writeFixtureAsync(
  "messages_dto",
  "legacy/src/messages/dto/messages.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const value: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.7)) continue;
      const make = FIELDS[key] ?? subject;
      value[key] = isQuery ? String(make(r) ?? "") : r.chance(0.1) ? odd(r) : make(r);
    }
    return { dto: name, body: value };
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
