// Run with parity/legacy as the working directory (`pnpm --filter api run parity:gen` does): the legacy request classes
// are decorated, and tsx reads the decorator settings from the working directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { StaffBody, StaffChanges, StaffImportBody, StaffQueryDto, StaffRoleBody } =
  await import("../legacy/src/staff/dto/staff.dto.ts");

const pipe = requestValidation();
const BODIES = {
  staff: StaffBody,
  changes: StaffChanges,
  role: StaffRoleBody,
  import: StaffImportBody,
} as const;
type Dto = keyof typeof BODIES | "query";

const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Meera  ",
    "Meera Iyer",
    "a\u00a0b",
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(160),
    "x".repeat(161),
    "x".repeat(500),
    "x".repeat(501),
    "😀".repeat(80),
    "😀".repeat(81),
    "teaching",
    "teacher",
    "active",
    "on leave",
    "female",
    "05/03/1988",
    "9876543210",
    "a@b.co",
    "teacher",
    "accountant",
  ]);
const good = (r: Rng, valid: unknown[], make: (r: Rng) => unknown): unknown =>
  r.chance(0.96) ? r.pick(valid) : make(r);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"]]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  firstName: (r) => good(r, ["Meera", "  Ravi  ", "A  B"], texts),
  lastName: (r) => good(r, ["Iyer", "", "Rao"], texts),
  employeeId: (r) => good(r, ["T-014", " e9 "], texts),
  category: (r) => good(r, ["teaching", "Admin", "driver"], texts),
  designation: (r) => good(r, ["Teacher", ""], texts),
  department: (r) => good(r, ["Science", ""], texts),
  gender: (r) => good(r, ["F", "male", "other"], texts),
  dateOfBirth: (r) => good(r, ["05/03/1988", "1988-03-05"], texts),
  joinedOn: (r) => good(r, ["2016-06-01"], texts),
  phone: (r) => good(r, ["9876543210", "+91 98765 43210"], texts),
  email: (r) => good(r, ["a@b.co", " A@B.CO "], texts),
  address: (r) => good(r, ["12 Lake Road", ""], texts),
  qualification: (r) => good(r, ["M.Sc."], texts),
  status: (r) => good(r, ["active", "on leave", "left"], texts),
  role: (r) => good(r, ["teacher", "accountant"], texts),
  invite: (r) =>
    r.chance(0.9)
      ? r.pick([
          { role: "teacher" },
          {},
          { role: null },
          { role: "x".repeat(41) },
          { role: 5 },
          { role: "a", extra: 1 },
        ])
      : odd(r),
  rows: (r) =>
    r.chance(0.93)
      ? r.pick([[{ fullName: "A B" }], [{}, {}], Array.from({ length: 10_001 }, () => ({})), []])
      : odd(r),
  dryRun: (r) => r.pick([true, false, "true", 1, null]),
  repeat: (r) => r.pick([true, false, "yes", null]),
};
const STAFF_FIELDS = [
  "firstName",
  "lastName",
  "employeeId",
  "category",
  "designation",
  "department",
  "gender",
  "dateOfBirth",
  "joinedOn",
  "phone",
  "email",
  "address",
  "qualification",
  "status",
  "invite",
];
const OF: Record<Dto, readonly string[]> = {
  staff: STAFF_FIELDS,
  changes: STAFF_FIELDS,
  role: ["role"],
  import: ["rows", "dryRun", "repeat"],
  query: ["q", "limit", "offset", "category", "status", "sort"],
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

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "staff_dto",
  "legacy/src/staff/dto/staff.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    if (dto !== "query" && r.chance(0.03)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (
        !r.chance(
          (dto === "staff" && key === "firstName") || dto === "role" || key === "rows"
            ? 0.92
            : 0.45,
        )
      )
        continue;
      if (dto === "query") {
        body[key] = key === "limit" || key === "offset" ? pageText(r) : texts(r);
      } else {
        body[key] = r.chance(0.02) ? odd(r) : FIELDS[key]!(r);
      }
    }
    if (r.chance(0.05)) body.unknown = "x";
    return { dto, body };
  },
  async (input) => {
    const isQuery = input.dto === "query";
    try {
      const value = await pipe.transform(input.body, {
        type: isQuery ? "query" : "body",
        metatype: isQuery ? StaffQueryDto : BODIES[input.dto as keyof typeof BODIES],
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  1000,
);
