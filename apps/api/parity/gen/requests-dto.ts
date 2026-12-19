// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/requests-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/requests/dto/requests.dto.ts");

const pipe = requestValidation();
const BODIES = {
  request: dto.RequestBody,
  assign: dto.AssignBody,
  decision: dto.DecisionBody,
  comment: dto.CommentBody,
  escalate: dto.EscalateBody,
  reply: dto.PortalCommentBody,
} as const;
const QUERIES = { requests: dto.RequestsQueryDto } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const long = (n: number) => "x".repeat(n);
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Bus  ",
    long(64),
    long(65),
    long(80),
    long(81),
    long(120),
    long(121),
    long(500),
    long(501),
    long(1000),
    long(1001),
    long(2000),
    long(2001),
    long(4000),
    long(4001),
    "😀".repeat(120),
    "😀".repeat(121),
    "leave",
    "certificate",
    "fee",
    "transport",
    "records",
    "complaint",
    "other",
    "Leave",
    "open",
    "in-progress",
    "approved",
    "declined",
    "resolved",
    "withdrawn",
    "needs-me",
    "all",
    "mine",
    "due",
    "newest",
    "normal",
    "urgent",
    "desk",
    "portal",
    "phone",
    "email",
    "2026-11-16",
    "2026-11-1",
    "2026-13-45",
    "26-11-16",
    "REQ-0007",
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
const GOOD: Record<string, unknown> = {
  type: "leave",
  subject: "Fever",
  details: "Two days",
  studentId: "s1",
  fromDate: "2026-11-16",
  toDate: "2026-11-18",
  priority: "urgent",
  channel: "phone",
  memberId: "m1",
  outcome: "approved",
  note: "Fine",
  body: "Hello",
  internal: true,
  reason: "Waiting",
  queue: "all",
  status: "open",
  sort: "newest",
  q: "bus",
  limit: "25",
  offset: "0",
};
const FIELDS: Record<string, (r: Rng) => unknown> = {
  memberId: (r) => r.pick([null, "m1", long(64), long(65), 5, "", undefined]),
  internal: odd,
};
const OF: Record<Name, readonly string[]> = {
  request: [
    "type",
    "subject",
    "details",
    "studentId",
    "fromDate",
    "toDate",
    "priority",
    "channel",
    "unknown",
  ],
  assign: ["memberId", "unknown"],
  decision: ["outcome", "note", "unknown"],
  comment: ["body", "internal", "unknown"],
  escalate: ["reason", "unknown"],
  reply: ["body", "unknown"],
  requests: ["queue", "type", "status", "sort", "q", "limit", "offset", "unknown"],
};
const REQUIRED = new Set(["type", "subject", "outcome", "body"]);

await writeFixtureAsync(
  "requests_dto",
  "legacy/src/requests/dto/requests.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04))
      return { dto: name, body: r.pick([null, undefined, [], [1], "x", 5, true]) };
    const body: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!(REQUIRED.has(key) && !isQuery ? r.chance(0.9) : r.chance(0.5))) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : r.chance(0.65) && key in GOOD
              ? GOOD[key]
              : texts(r);
      } else if (r.chance(0.6) && key in GOOD) {
        body[key] = GOOD[key];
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
