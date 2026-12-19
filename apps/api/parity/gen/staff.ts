import { parseCategory, parseStatus } from "../legacy/src/staff/staff-fields.ts";
import { parseStaffRow } from "../legacy/src/staff/staff-import-rows.ts";
import { parseGender } from "../legacy/src/students/student-fields.ts";
import { staffChanges } from "../legacy/src/records/changes/staff-changes.ts";
import { describeChanges } from "../legacy/src/records/changes/student-changes.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const YEAR = new Date().getFullYear();

const WORDS = [
  "teaching",
  "Teacher",
  " FACULTY ",
  "lecturer",
  "instructor",
  "trainer",
  "academic",
  "administrative",
  "Admin",
  "office staff",
  "clerical",
  "non-teaching",
  "support",
  "Support Staff",
  "driver",
  "security",
  "maintenance",
  "active",
  "Working",
  "current",
  "on leave",
  "on-leave",
  "LEAVE",
  "left",
  "Resigned",
  "retired",
  "former",
  "inactive",
  "male",
  "M",
  "boy",
  "Woman",
  "f",
  "girl",
  "other",
  "O",
  "transgender",
  "Non-Binary",
  "nonbinary",
  "",
  " ",
  "pilot",
  "busy",
  "robot",
  "teach",
  "x".repeat(50),
];

writeFixture(
  "staff_words",
  "legacy/src/staff/staff-fields.ts",
  (r) => ({ word: r.pick(WORDS) }),
  (i) => ({
    category: parseCategory(i.word) ?? null,
    status: parseStatus(i.word) ?? null,
    gender: parseGender(i.word) ?? null,
    categoryKnown: parseCategory(i.word) !== undefined,
    statusKnown: parseStatus(i.word) !== undefined,
    genderKnown: parseGender(i.word) !== undefined,
  }),
);

const cell = (r: Rng, good: unknown[], bad: unknown[]): unknown =>
  r.chance(0.12) ? undefined : r.chance(0.2) ? r.pick(bad) : r.pick(good);
const DATES = [
  "05/03/1988",
  "1988-03-05",
  "2016-06-01",
  "31/02/2014",
  "soon",
  "",
  "  ",
  "2014-3-5",
  "01.02.2010",
  "15/06/2999",
];

writeFixture(
  "staff_import_row",
  "legacy/src/staff/staff-import-rows.ts",
  (r) => {
    const row: Record<string, unknown> = {};
    const set = (key: string, value: unknown) => {
      if (value !== undefined) row[key] = value;
    };
    set("line", cell(r, [4, 12, "7", " 9 "], [0, -3, 2.5, "x", null, true, ""]));
    set(
      "firstName",
      r.chance(0.75)
        ? r.pick(["Meera", "  Ravi  ", "A  B", "x".repeat(90)])
        : cell(r, ["Meera"], ["", " ", 5, null]),
    );
    set("lastName", cell(r, ["Iyer", " Rao ", "x".repeat(90)], ["", null, 7]));
    set(
      "fullName",
      cell(r, ["Meera Iyer", "Ravi Kumar Rao", "Single", "  Two   Words "], ["", " ", 5]),
    );
    set("employeeId", cell(r, ["T-014", " e9 ", "x".repeat(50)], ["", " ", 14, null]));
    set("category", cell(r, ["Teacher", "admin", "driver", "teaching"], ["pilot", "", " "]));
    set("designation", cell(r, ["Physics teacher", "x".repeat(100)], ["", null]));
    set("department", cell(r, ["Science", "x".repeat(100)], [""]));
    set("gender", cell(r, ["F", "male", "Other", "woman"], ["robot", "", " "]));
    set("dateOfBirth", cell(r, DATES.slice(0, 3), DATES));
    set("joinedOn", cell(r, DATES.slice(0, 3), DATES));
    set(
      "phone",
      cell(
        r,
        ["98765 43210", "+91 98765-43210", 9876543210, "044 2345 6789"],
        ["12", "", " ", null, "abc", true],
      ),
    );
    set("email", cell(r, [" Meera@School.Example ", "a@b.co"], ["nope", "", " ", 5, null]));
    set("address", cell(r, ["12  Lake Road ", "x".repeat(600)], [""]));
    set("qualification", cell(r, ["M.Sc., B.Ed.", "x".repeat(200)], [""]));
    set("status", cell(r, ["on leave", "active", "Retired"], ["busy", "", " "]));
    const raw = r.chance(0.05) ? r.pick([null, 5, "x", true]) : row;
    return { raw, index: r.int(0, 9), year: YEAR };
  },
  (i) => {
    const out = parseStaffRow(i.raw, i.index);
    return out.ok ? { ok: out.row } : { err: { line: out.line, message: out.message } };
  },
);

const NAMES = ["Meera", "Ravi", "A {b}", "  Spaced  "];
const base = (r: Rng) => ({
  firstName: r.pick(NAMES),
  lastName: r.pick(["Iyer", "", "Rao"]),
  employeeId: r.pick([null, "T-1", ""]),
  category: r.pick(["teaching", "administrative", "support"]),
  designation: r.pick(["", "Teacher", "Head {x}"]),
  department: r.pick(["", "Science"]),
  status: r.pick(["active", "on-leave", "left"]),
  gender: r.pick([null, "male", "female", "other"]),
  dateOfBirth: r.pick([null, "1988-03-05"]),
  joinedOn: r.pick([null, "2016-06-01"]),
  phone: r.pick(["", "9876543210"]),
  email: r.pick(["", "a@b.co"]),
  address: r.pick(["", "12 Lake Road"]),
  qualification: r.pick(["", "M.Sc."]),
});

writeFixture(
  "staff_changes",
  "legacy/src/records/changes/staff-changes.ts",
  (r) => {
    const before = base(r);
    const after = { ...before };
    const keys = Object.keys(before) as (keyof typeof before)[];
    for (let n = r.pick([0, 1, 1, 1, 2, 3, 6]); n > 0; n--) {
      const key = r.pick(keys);
      after[key] = base(r)[key] as never;
    }
    return { before, after };
  },
  (i) => {
    const changes = staffChanges(i.before, i.after);
    return { changes, said: changes.length > 0 ? String(describeChanges(changes)) : null };
  },
);
