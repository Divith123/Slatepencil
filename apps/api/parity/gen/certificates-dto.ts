// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/certificates-dto.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/certificates/dto/certificates.dto.ts");

const pipe = requestValidation();
const BODIES = {
  template: dto.TemplateBody,
  changes: dto.TemplateChanges,
  archive: dto.ArchiveBody,
  prepare: dto.PrepareBody,
  draft: dto.DraftChanges,
  revoke: dto.RevokeBody,
} as const;
const QUERIES = { register: dto.CertificatesQueryDto } as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const text =
  (max: number) =>
  (r: Rng): unknown =>
    r.pick([
      "",
      " ",
      "Transfer",
      "  padded  ",
      "x".repeat(max),
      "x".repeat(max + 1),
      "😀".repeat(max),
      "😀".repeat(max + 1),
      "a\u00a0b",
      5,
      null,
    ]);

const GOOD: Record<string, unknown> = {
  kind: "transfer",
  name: "Transfer certificate",
  prefix: "TC",
  title: "Transfer",
  body: "{{name}} left.",
  signatoryName: "R. Iyer",
  signatoryTitle: "Principal",
  archived: true,
  templateId: ID,
  studentId: ID,
  purpose: "Moving",
  remarks: "None",
  reason: "Printed in error",
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  kind: (r) =>
    r.pick([
      "enrolment",
      "transfer",
      "character",
      "completion",
      "letter",
      "",
      "other",
      "Transfer",
      5,
      null,
    ]),
  name: text(80),
  prefix: (r) =>
    r.pick(["TC", "A1B2C3D4", "ABCDEFGHI", "tc", "", " TC ", "TC-1", "TC\n", "T C", "É", 5, null]),
  title: text(120),
  body: text(6000),
  signatoryName: text(120),
  signatoryTitle: text(120),
  archived: (r) => r.pick([true, false, "true", 1, 0, null]),
  templateId: (r) => r.pick([ID, "nope", "", ID.toUpperCase(), 5, null]),
  studentId: (r) => r.pick([ID, "nope", "", ID.toUpperCase(), 5, null]),
  requestId: (r) => r.pick([ID, "nope", "", 5, null]),
  purpose: text(300),
  remarks: text(2000),
  reason: text(500),
  status: (r) => r.pick(["draft", "issued", "revoked", "", "other", "Issued"]),
  q: (r) =>
    r.pick([
      "",
      " ",
      "TC-2026",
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
  template: [
    "kind",
    "name",
    "prefix",
    "title",
    "body",
    "signatoryName",
    "signatoryTitle",
    "unknown",
  ],
  changes: ["name", "prefix", "title", "body", "signatoryName", "signatoryTitle", "unknown"],
  archive: ["archived", "unknown"],
  prepare: ["templateId", "studentId", "requestId", "purpose", "remarks", "unknown"],
  draft: ["purpose", "remarks", "unknown"],
  revoke: ["reason", "unknown"],
  register: ["status", "kind", "studentId", "limit", "offset", "q", "unknown"],
};
const WANT = [
  "Keep the heading under 120 characters.",
  "Keep the wording under 6,000 characters.",
  "Keep the name under 120 characters.",
  "Keep the position under 120 characters.",
  "Choose the kind of certificate.",
  "Keep the name under 80 characters.",
  "Use one to eight capital letters or digits.",
  "archived must be a boolean value",
  "Choose a template.",
  "Choose {a person}.",
  "That request was not found.",
  "Keep the purpose under 300 characters.",
  "Keep the remarks under 2,000 characters.",
  "Keep the reason under 500 characters.",
  "status must be one of the following values: draft, issued, revoked",
  "kind must be one of the following values: enrolment, transfer, character, completion, letter",
  "That is not a valid id.",
  "Search for at most 80 characters.",
  "The page size must be a whole number.",
  "The offset must be a whole number.",
  "limit must not be greater than 200",
  "limit must not be less than 1",
  "offset must not be less than 0",
];
const seen = new Map<string, number>();

await writeFixtureAsync(
  "certificates_dto",
  "legacy/src/certificates/dto/certificates.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    const value: Record<string, unknown> = {};
    // Mostly valid fields, so the later fields' sentences are reached too.
    const mostly = r.chance(0.5);
    for (const key of OF[name]) {
      if (!r.chance(mostly ? 0.9 : 0.6)) continue;
      const make = FIELDS[key] ?? FIELDS.unknown!;
      const good =
        mostly && !isQuery && r.chance(0.75) ? ((): unknown => GOOD[key] ?? make(r))() : undefined;
      value[key] = isQuery
        ? String(make(r) ?? "")
        : good !== undefined
          ? good
          : r.chance(0.1)
            ? odd(r)
            : make(r);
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
  1600,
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
