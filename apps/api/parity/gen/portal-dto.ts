// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/portal-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/portal/dto/portal.dto.ts");

const pipe = requestValidation();
const BODIES = { invite: dto.GuardianInviteBody } as const;
const QUERIES = {
  month: dto.MonthQueryDto,
  scope: dto.TermScopeQueryDto,
  page: dto.PortalNoticesQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const guardians = (r: Rng): unknown =>
  r.pick([
    [ID],
    [],
    [ID, ID],
    Array.from({ length: 50 }, (_, i) => `g${i}`),
    Array.from({ length: 51 }, (_, i) => `g${i}`),
    "x",
    null,
    [5],
    [null],
    {},
    ["a", 5],
    7,
  ]);
const FIELDS: Record<string, (r: Rng) => unknown> = {
  guardianIds: guardians,
  month: (r) =>
    r.pick([
      "2026-10",
      "2026-13",
      "",
      "x".repeat(10),
      "x".repeat(11),
      "😀".repeat(10),
      "😀".repeat(11),
      "2026-1",
      " 2026-10",
    ]),
  yearId: (r) => r.pick([ID, "", "x".repeat(64), "x".repeat(65), "😀".repeat(64), "😀".repeat(65)]),
  termId: (r) => r.pick([ID, "", "x".repeat(64), "x".repeat(65), "y"]),
  limit: (r) => r.pick(["1", "200", "201", "0", "-1", "abc", "", " 5 ", "2.5", "100"]),
  offset: (r) => r.pick(["0", "10", "-1", "abc", "", "1.5", " 7 "]),
  unknown: (r) => r.pick(["x", 5, null]),
};
const OF: Record<Name, readonly string[]> = {
  invite: ["guardianIds", "unknown"],
  month: ["month", "unknown"],
  scope: ["yearId", "termId", "unknown"],
  page: ["limit", "offset", "unknown"],
};
const WANT = [
  "Choose who to invite.",
  "Invite at most 50 people at a time.",
  "month must be shorter than or equal to 10 characters",
  "yearId must be shorter than or equal to 64 characters",
  "termId must be shorter than or equal to 64 characters",
  "The page size must be a whole number.",
  "The offset must be a whole number.",
  "limit must not be greater than 200",
  "limit must not be less than 1",
  "offset must not be less than 0",
];
const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];
const seen = new Map<string, number>();

await writeFixtureAsync(
  "portal_dto",
  "legacy/src/portal/dto/portal.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.08)) return { dto: name, body: r.pick(wholeBodies) };
    const value: Record<string, unknown> = {};
    for (const key of OF[name]) {
      if (!r.chance(0.7)) continue;
      const make = FIELDS[key] ?? FIELDS.unknown!;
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
  900,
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
