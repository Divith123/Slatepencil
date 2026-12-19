// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/admissions-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from the working
// directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const admissions = await import("../legacy/src/admissions/dto/admissions.dto.ts");
const leads = await import("../legacy/src/admissions/dto/leads.dto.ts");

const pipe = requestValidation();
const BODIES = {
  applicant: admissions.ApplicantBody,
  changes: admissions.ApplicantChanges,
  move: admissions.MoveBody,
  enroll: admissions.EnrollBody,
  paper: admissions.PaperBody,
  paperStatus: admissions.PaperStatusBody,
  contact: leads.ContactBody,
} as const;
const QUERIES = {
  applicants: admissions.ApplicantsQueryDto,
  board: admissions.BoardQueryDto,
  leads: leads.LeadsQueryDto,
  matches: leads.MatchesQueryDto,
} as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Asha  ",
    "Asha Rao",
    "a\u00a0b",
    "\u2028x\u2028",
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(64),
    "x".repeat(65),
    "x".repeat(80),
    "x".repeat(81),
    ` ${"x".repeat(80)} `,
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(160),
    "x".repeat(161),
    "x".repeat(300),
    "x".repeat(301),
    "x".repeat(500),
    "x".repeat(501),
    "😀".repeat(80),
    "😀".repeat(81),
    "male",
    "F",
    "05/03/2014",
    "+91 98765 43210",
    "a@b.co",
    "mother",
    "walk-in",
    "enquiry",
    "applied",
    "offered",
    "accepted",
    "enrolled",
    "declined",
    "required",
    "received",
    "verified",
    "phone",
    "email",
    "whatsapp",
    "visit",
    "other",
    "true",
    "false",
    "mine",
    "name",
    "-enquired",
    "recent",
    UUID,
    UUID.toUpperCase(),
    "3f2c1a9e-0000-4000-8000-00000000000",
    "not-a-uuid",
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
const ids = (r: Rng): unknown => (r.chance(0.7) ? UUID : texts(r));

// Valid values are favoured so a body gets past its first fields often enough to test the rest.
const GOOD: Record<string, string> = {
  firstName: "Asha",
  lastName: "Rao",
  guardianName: "Meera Rao",
  address: "12 Main Road",
  gender: "female",
  dateOfBirth: "05/03/2014",
  phone: "+91 98765 43210",
  email: "meera@example.test",
  guardianRelation: "mother",
  source: "phone",
  campaign: "Open day",
  ownerId: UUID,
  classId: UUID,
  to: "applied",
  reason: "Too far",
  sectionId: UUID,
  admissionNumber: "A-12",
  name: "Birth certificate",
  status: "verified",
  channel: "phone",
  note: "Spoke to mum",
  q: "asha",
  stage: "applied,offered",
  owner: "mine",
  overdue: "true",
  sort: "-name",
};
const REQUIRED = new Set(["firstName", "to", "name", "status", "channel"]);

const OF: Record<Dto, readonly string[]> = {
  applicant: [
    "firstName",
    "lastName",
    "guardianName",
    "address",
    "gender",
    "dateOfBirth",
    "phone",
    "email",
    "guardianRelation",
    "source",
    "campaign",
    "ownerId",
    "classId",
    "unknown",
  ],
  changes: [
    "firstName",
    "lastName",
    "guardianName",
    "address",
    "gender",
    "dateOfBirth",
    "phone",
    "email",
    "guardianRelation",
    "source",
    "campaign",
    "ownerId",
    "classId",
    "unknown",
  ],
  move: ["to", "reason", "sectionId", "unknown"],
  enroll: ["admissionNumber", "unknown"],
  paper: ["name", "unknown"],
  paperStatus: ["status", "unknown"],
  contact: ["channel", "note", "unknown"],
  applicants: ["q", "limit", "offset", "stage", "classId", "sort", "unknown"],
  board: ["q", "classId", "unknown"],
  leads: [
    "q",
    "limit",
    "offset",
    "stage",
    "classId",
    "owner",
    "source",
    "overdue",
    "sort",
    "unknown",
  ],
  matches: ["phone", "email", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "admissions_dto",
  "legacy/src/admissions/dto/{admissions,leads}.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!(REQUIRED.has(key) && !isQuery ? r.chance(0.9) : r.chance(0.5))) continue;
      const good = GOOD[key];
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : r.chance(0.65) && good
              ? good
              : texts(r);
      } else if (r.chance(0.6) && good !== undefined) {
        body[key] = good;
      } else if (key === "ownerId" || key === "classId" || key === "sectionId") {
        body[key] = r.chance(0.15) ? odd(r) : ids(r);
      } else {
        body[key] = r.chance(0.12) ? odd(r) : texts(r);
      }
    }
    return { dto, body };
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
  1200,
);
