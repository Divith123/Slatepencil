// Row readers and planners of the spreadsheet imports, run on seeded rows. The cells are skewed
// toward the edges the readers handle: blanks, long text, braces that must not be read as
// concepts, numbers where text is expected, dates in every form, and lines that are not lines.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";

// The legacy readers load the API's configuration when imported: give it the synthetic environment first.
Object.assign(process.env, SYNTHETIC_ENV);
const { ROLES } = await import("../legacy/src/workspace/roles.ts");
const { parseApplicantRow, planApplicants } =
  await import("../legacy/src/bulk/applicants/applicant-rows.ts");
const { parseBookRow } = await import("../legacy/src/bulk/books/book-rows.ts");
const { mergeClasses, parseClassRow } = await import("../legacy/src/bulk/classes/class-rows.ts");
const { planClasses } = await import("../legacy/src/bulk/classes/class-import.service.ts");
const { dueRowParser, feeRowParser, planDues, planFees } =
  await import("../legacy/src/bulk/fees/fee-rows.ts");
const { parseGuardianRow, planGuardians } =
  await import("../legacy/src/bulk/guardians/guardian-rows.ts");
const { parseInviteRow, planInvites } = await import("../legacy/src/bulk/invites/invite-rows.ts");
const { refuseRepeats } = await import("../legacy/src/bulk/runner.ts");
const { parseSubjectRow } = await import("../legacy/src/bulk/subjects/subject-rows.ts");
const { parseTransportRow } = await import("../legacy/src/bulk/transport/transport-rows.ts");
const { parseImportRow } = await import("../legacy/src/students/import-rows.ts");

import type { Rng } from "../lib/prng.ts";

const YEAR = new Date().getFullYear();
const SRC = "legacy/src/bulk";
const x = (n: number) => "x".repeat(n);

const blankish = (r: Rng): unknown =>
  r.pick(["", " ", "  ", null, undefined, true, false, [], {}, 0]);
const text = (r: Rng, sizes: number[], words: string[]): unknown => {
  const roll = r.next();
  if (roll < 0.03) return blankish(r);
  if (roll < 0.06) return r.pick([12, 3.5, 1e21, 0, -1, 9876543210]);
  if (roll < 0.12)
    return r.pick(["a{b}c", "{person}", "}{", "Ünï 日本 😀", "a\nb", "\u00a0x\u00a0", "x  y"]);
  if (roll < 0.2) return x(r.pick(sizes));
  if (roll < 0.25) return ` ${r.pick(words)} `;
  return r.pick(words);
};

const DATES = (r: Rng): unknown => {
  const roll = r.next();
  if (roll < 0.12) return r.pick(["", " ", null]);
  if (roll < 0.16) return r.pick([20140305, 5.5, true]);
  return r.pick([
    "05/03/2014",
    "5-3-2014",
    "05.03.2014",
    "2014-03-05",
    "2014-3-5",
    "2014-03-05T10:00",
    "2014-03-05 anything",
    "31/02/2014",
    "29/02/2016",
    "29/02/2015",
    "01/01/1899",
    "01/01/1900",
    `01/01/${YEAR + 1}`,
    `01/01/${YEAR + 2}`,
    "5/3/14",
    "abc",
    "13/13/2013",
  ]);
};
const PHONES = (r: Rng): unknown =>
  r.chance(0.25)
    ? r.pick(["", null, " "])
    : r.pick([
        "9876543210",
        "+91 98765-43210",
        "12345",
        "(044) 2345 6789",
        9876543210,
        123456,
        "abc",
        "+1234567",
        "1234567890123456",
        true,
        [],
        "٩٨٧٦٥٤٣٢١٠",
      ]);
const EMAILS = (r: Rng): unknown =>
  r.chance(0.25)
    ? r.pick(["", null, " "])
    : r.pick([
        "a@b.co",
        " A@B.CO ",
        "bad",
        "x@y",
        "a b@c.de",
        "a@b.c",
        5,
        true,
        `${x(250)}@b.co`,
        "q@r.st",
        "uÜ@b.co",
      ]);
const GENDERS = (r: Rng): unknown =>
  r.chance(0.3)
    ? r.pick(["", null])
    : r.pick(["male", "M", "Girl", "other", "NB", " non-binary ", "alien", "x"]);
const RELATIONS = (r: Rng): unknown =>
  r.chance(0.3)
    ? r.pick(["", null])
    : r.pick(["father", "Mum", "papa", "guardian", "uncle", "PARENT", "x"]);
const LINES = (r: Rng): unknown =>
  r.pick([3, "7", 0, -1, 2.5, "x", true, null, [4], [], "12 ", Number.MAX_SAFE_INTEGER + 2]);
const AMOUNTS = (r: Rng): unknown =>
  r.chance(0.08)
    ? r.pick(["", null, " "])
    : r.pick([
        "1500",
        "1,500.50",
        "₹ 1,00,000",
        "INR 2000",
        "0",
        "-5",
        "abc",
        "12.345",
        "1e3",
        2000,
        1.5,
        "1000000000000",
        "1000000000001",
        "99999999999999999",
      ]);

type Spec = Record<string, (r: Rng) => unknown>;
function rawRow(r: Rng, spec: Spec, whole = 0.02): unknown {
  if (r.chance(whole)) return r.pick([null, undefined, 5, "x", [], [1]]);
  const row: Record<string, unknown> = {};
  for (const [key, make] of Object.entries(spec)) {
    if (r.chance(0.93)) row[key] = make(r);
  }
  if (r.chance(0.1)) row.line = LINES(r);
  return row;
}
const field = (sizes: number[], words: string[]) => (r: Rng) => text(r, sizes, words);

const PERSON: Spec = {
  firstName: field([79, 80, 81, 200], ["Asha", "Rahul"]),
  lastName: field([79, 80, 81], ["Rao", "Kumar"]),
  fullName: field([119, 120, 121, 200], ["Asha Rao", "Rahul Kumar Sharma", "Cher"]),
  gender: GENDERS,
  dateOfBirth: DATES,
};
const SPECS: Record<string, Spec> = {
  subject: {
    name: field([59, 60, 61, 200], ["Maths", "Art"]),
    code: field([11, 12, 13, 99, 100], ["MA", "ART"]),
  },
  book: {
    title: field([199, 200, 201], ["Emma", "The Hobbit"]),
    author: field([119, 120, 121], ["Austen"]),
    isbn: field([19, 20, 21], ["978-3-16"]),
    category: (r) =>
      text(
        r,
        [40, 41],
        [
          "Fiction",
          "non-fiction",
          "Non Fiction",
          "NON_FICTION",
          "reference",
          "comics",
          " Text_book ",
          "competition",
          "textbook",
        ],
      ),
    copies: (r) =>
      r.chance(0.5)
        ? r.pick([
            "",
            "1",
            "9999",
            "10000",
            "0",
            "-1",
            "2.5",
            "1e2",
            "0x10",
            " 7 ",
            "abc",
            "Infi",
            3,
            3.5,
            true,
            "1_0",
            "+5",
            ".5e1",
          ])
        : text(r, [4, 5], ["2"]),
  },
  transport: {
    admissionNumber: field([39, 40, 41], ["A-1", "a-2"]),
    routeCode: field([19, 20, 21], ["r1", "R2", "ß1"]),
    stopName: field([79, 80, 81], ["Main gate", "Park"]),
  },
  guardian: {
    admissionNumber: field([59, 60, 61], ["A-1", "a-2"]),
    name: field([119, 120, 121], ["Rita Rao", "Sam"]),
    relation: RELATIONS,
    phone: PHONES,
    email: EMAILS,
  },
  applicant: {
    ...PERSON,
    guardianName: field([119, 120, 121], ["Rita Rao"]),
    guardianRelation: RELATIONS,
    phone: PHONES,
    email: EMAILS,
    address: field([499, 500, 501], ["1 Main St"]),
    className: field([79, 80, 81], ["Class 5", "5", "Grade 6", "7"]),
    stage: (r) =>
      text(
        r,
        [40, 41],
        [
          "",
          "enquiry",
          "Applied",
          "lead",
          "declined",
          "withdrew",
          "enrolled",
          "offer",
          "weird",
          "walk in",
        ],
      ),
    source: (r) => text(r, [30, 31], ["walk in", "Phone", "web", "friend", "ad", "mystery"]),
    enquiredOn: DATES,
    reason: field([299, 300, 301], ["Moved away", "Fees"]),
  },
  fee: {
    name: field([79, 80, 81, 200], ["Tuition", "Bus"]),
    amount: AMOUNTS,
    className: field([79, 80, 81], ["Class 5", "5", "", "Grade 6"]),
    dueDate: DATES,
  },
  due: {
    admissionNumber: field([59, 60, 61], ["A-1", "a-2", "A-3"]),
    name: field([79, 80, 81, 200], ["Opening balance", "Library fine"]),
    amount: AMOUNTS,
    dueDate: DATES,
  },
  student: {
    ...PERSON,
    admissionNumber: field([39, 40, 41], ["A-1", "a-2"]),
    admissionDate: DATES,
    address: field([499, 500, 501], ["1 Main St"]),
    className: field([39, 40, 41], ["Class 5", "5"]),
    sectionName: field([19, 20, 21], ["A", "b"]),
    status: (r) =>
      text(
        r,
        [30, 31],
        ["", "Current", "former", "Passed out", "left_school", "graduated", "weird"],
      ),
    guardianName: field([119, 120, 121], ["Rita Rao"]),
    guardianRelation: RELATIONS,
    guardianPhone: PHONES,
    guardianEmail: EMAILS,
  },
  invite: {
    email: (r) =>
      r.chance(0.5) ? EMAILS(r) : text(r, [253, 254, 255], ["a@b.co", "T@School.org"]),
    role: (r) =>
      text(
        r,
        [40, 41],
        ["", "teacher", "Front desk", "front_desk", "owner", "Admin", "cook", "guardian"],
      ),
  },
  class: {
    name: field([39, 40, 41, 200], ["Class 5", "Grade 6", "Nursery"]),
    stage: (r) =>
      text(
        r,
        [40, 41],
        [
          "",
          "Primary",
          "Higher secondary",
          "middle_school",
          "pre-primary",
          "senior",
          "High School",
          "weird",
        ],
      ),
    sections: (r) =>
      r.chance(0.4)
        ? r.pick([
            "A,B,C",
            "A\nB\nC",
            "A; B",
            "",
            "A, a, B",
            `${x(20)},${x(21)}`,
            Array.from({ length: 27 }, (_, i) => `S${i}`).join(","),
            null,
            5,
            ["A", "B"],
          ])
        : text(r, [400, 401], ["A", "B,C"]),
    capacity: (r) =>
      text(r, [10, 11], ["", "30", "0", "5000", "5001", "2.5", "-3", "abc", "1e3", " 40 "]),
  },
};

const ok = (row: unknown) => JSON.parse(JSON.stringify(row ?? null)) as unknown;
const rows = (r: Rng, kind: string, n: number): unknown[] =>
  Array.from({ length: n }, () => rawRow(r, SPECS[kind] as Spec));

function reader(
  name: string,
  kind: string,
  legacy: string,
  parse: (raw: unknown, index: number, currency: string) => unknown,
): void {
  writeFixture(
    name,
    legacy,
    (r) => ({
      raw: rawRow(r, SPECS[kind] as Spec),
      index: r.int(0, 30),
      year: YEAR,
      currency: r.pick(["USD", "INR", "JPY", "KWD"]),
    }),
    (i) => ok(parse(i.raw, i.index, i.currency)),
    800,
  );
}

reader("bulk_subject_row", "subject", `${SRC}/subjects/subject-rows.ts`, (raw, index) =>
  parseSubjectRow(raw, index),
);
reader("bulk_book_row", "book", `${SRC}/books/book-rows.ts`, (raw, index) =>
  parseBookRow(raw, index),
);
reader("bulk_transport_row", "transport", `${SRC}/transport/transport-rows.ts`, (raw, index) =>
  parseTransportRow(raw, index),
);
reader("bulk_guardian_row", "guardian", `${SRC}/guardians/guardian-rows.ts`, (raw, index) =>
  parseGuardianRow(raw, index),
);
reader("bulk_applicant_row", "applicant", `${SRC}/applicants/applicant-rows.ts`, (raw, index) =>
  parseApplicantRow(raw, index),
);
reader("bulk_fee_row", "fee", `${SRC}/fees/fee-rows.ts`, (raw, index, currency) =>
  feeRowParser(currency)(raw, index),
);
reader("bulk_due_row", "due", `${SRC}/fees/fee-rows.ts`, (raw, index, currency) =>
  dueRowParser(currency)(raw, index),
);
reader("bulk_student_row", "student", "legacy/src/students/import-rows.ts", (raw, index) =>
  parseImportRow(raw, index),
);
reader("bulk_class_row", "class", `${SRC}/classes/class-rows.ts`, (raw, index) =>
  parseClassRow(raw, index),
);

const roles = ROLES.filter((role) => role.assignable).map((role) => ({
  id: role.id,
  label: role.label,
}));
writeFixture(
  "bulk_invite_row",
  `${SRC}/invites/invite-rows.ts`,
  (r) => ({ raw: rawRow(r, SPECS.invite as Spec), index: r.int(0, 30), roles }),
  (i) => ok(parseInviteRow(i.raw, i.index)),
  400,
);

// Planners: the readers' own output set against what the institution already has.
const CLASSES = [
  { id: "c5", name: "Class 5" },
  { id: "c6", name: "Class 6" },
  { id: "g6", name: "Grade 6" },
  { id: "g7", name: "Grade 7" },
  { id: "nur", name: "Nursery" },
];
const classPool = (r: Rng) => CLASSES.filter(() => r.chance(0.7));
const kept = <T>(
  raw: unknown[],
  parse: (raw: unknown, index: number) => { ok: boolean; row?: T },
): T[] =>
  raw.flatMap((item, index) => {
    const read = parse(item, index);
    return read.ok && read.row !== undefined ? [read.row] : [];
  });
// Rows that mostly repeat each other and what is stored, so the planners meet repeats.
const REPEAT = {
  fee: {
    name: (r: Rng) => r.pick(["Tuition", "tuition", "Bus"]),
    amount: (r: Rng) => r.pick(["100", "250.50"]),
    className: (r: Rng) => r.pick(["", "Class 5", "5", "6", "Grade 6", "9"]),
    dueDate: (r: Rng) => r.pick(["01/04/2024", "2024-04-02"]),
  },
  due: {
    admissionNumber: (r: Rng) => r.pick(["A-1", "a-1", "A-2", "A-9"]),
    name: (r: Rng) => r.pick(["", "Opening balance", "Library fine"]),
    amount: (r: Rng) => r.pick(["100", "250.50"]),
    dueDate: (r: Rng) => r.pick(["", "", "01/04/2024"]),
  },
  guardian: {
    admissionNumber: (r: Rng) => r.pick(["A-1", "a-2", "A-3", "A-9"]),
    name: (r: Rng) => r.pick(["Rita", "rita", "Sam", "Tom", "Una", "Vic", "Wes", "Xan", "Yul"]),
    phone: (r: Rng) => r.pick(["9876543210", "9876543211", ""]),
    relation: (r: Rng) => r.pick(["", "father"]),
  },
  applicant: {
    firstName: (r: Rng) => r.pick(["Asha", "asha", "Ravi"]),
    lastName: (r: Rng) => r.pick(["Rao", "Nair"]),
    phone: (r: Rng) => r.pick(["9876543210", "", "9999999999"]),
    email: (r: Rng) => r.pick(["", "A@b.co"]),
    dateOfBirth: (r: Rng) => r.pick(["", "05/03/2014"]),
    className: (r: Rng) => r.pick(["", "Class 5", "5", "6", "Grade 6", "9"]),
    stage: (r: Rng) => r.pick(["", "applied", "lead", "declined"]),
    reason: (r: Rng) => r.pick(["", "Fees"]),
    guardianName: () => "Rita",
    phone2: () => "",
  },
};
const repeatRows = (r: Rng, kind: keyof typeof REPEAT, n: number): unknown[] =>
  Array.from({ length: n }, () => {
    const spec = REPEAT[kind] as Spec;
    const row: Record<string, unknown> = {};
    for (const [key, make] of Object.entries(spec)) if (r.chance(0.9)) row[key] = make(r);
    if (kind === "due" || kind === "fee") row.dueDate ??= "01/04/2024";
    return row;
  });

writeFixture(
  "bulk_plan_fees",
  `${SRC}/fees/fee-rows.ts`,
  (r) => ({
    raw: repeatRows(r, "fee", r.int(1, 8)),
    classes: classPool(r),
    have: Array.from({ length: r.int(0, 3) }, () => ({
      name: r.pick(["Tuition", "bus", "Lab"]),
      classId: r.pick([null, "c5", "g6"]),
    })),
    currency: "USD",
    year: YEAR,
  }),
  (i) => ok(planFees(kept(i.raw, feeRowParser(i.currency)), i.classes, i.have)),
);
writeFixture(
  "bulk_plan_dues",
  `${SRC}/fees/fee-rows.ts`,
  (r) => ({
    raw: repeatRows(r, "due", r.int(1, 8)),
    students: Object.fromEntries(
      ["a-1", "a-2"].filter(() => r.chance(0.8)).map((k, n) => [k, `s${n + 1}`]),
    ),
    existing: Array.from({ length: r.int(0, 3) }, () => ({
      studentId: r.pick(["s1", "s2"]),
      name: r.pick(["Opening balance", "Library fine"]),
      amount: r.pick([10_000, 25_050]),
      dueDate: r.pick(["2024-04-01", "2024-05-01"]),
    })),
    today: "2024-04-01",
    currency: "USD",
    year: YEAR,
  }),
  (i) =>
    ok(
      planDues(
        kept(i.raw, dueRowParser(i.currency)),
        new Map(Object.entries(i.students)),
        i.existing,
        i.today,
      ),
    ),
);
writeFixture(
  "bulk_plan_guardians",
  `${SRC}/guardians/guardian-rows.ts`,
  (r) => ({
    raw: repeatRows(r, "guardian", r.int(1, 10)),
    students: Object.fromEntries(["a-1", "a-2", "a-3"].map((k, n) => [k, `s${n + 1}`])),
    have: Array.from({ length: r.int(0, 8) }, () => ({
      studentId: r.pick(["s1", "s2", "s3"]),
      name: r.pick(["Rita", "Sam", "Tom"]),
      phone: r.pick(["9876543210", ""]),
    })),
  }),
  (i) =>
    ok(planGuardians(kept(i.raw, parseGuardianRow), new Map(Object.entries(i.students)), i.have)),
);
writeFixture(
  "bulk_plan_applicants",
  `${SRC}/applicants/applicant-rows.ts`,
  (r) => ({
    raw: repeatRows(r, "applicant", r.int(1, 8)),
    classes: classPool(r),
    have: Array.from({ length: r.int(0, 3) }, () => ({
      firstName: r.pick(["Asha", "Ravi"]),
      lastName: "Rao",
      phone: r.pick(["9876543210", ""]),
      email: r.pick(["", "a@b.co"]),
      dateOfBirth: r.pick([null, "2014-03-05"]),
    })),
    year: YEAR,
  }),
  (i) => ok(planApplicants(kept(i.raw, parseApplicantRow), i.classes, i.have)),
);
writeFixture(
  "bulk_plan_invites",
  `${SRC}/invites/invite-rows.ts`,
  (r) => ({
    raw: Array.from({ length: r.int(1, 8) }, () => ({
      email: r.pick(["a@b.co", "A@b.co", "c@d.ef", "e@f.gh"]),
      role: r.pick(["", "teacher", "Front desk", "admin"]),
    })),
    members: ["c@d.ef", "z@z.zz"].filter(() => r.chance(0.5)),
  }),
  (i) => ok(planInvites(kept(i.raw, parseInviteRow), new Set(i.members))),
);
writeFixture(
  "bulk_plan_classes",
  `${SRC}/classes/class-import.service.ts`,
  (r) => ({
    raw: Array.from({ length: r.int(1, 8) }, () => ({
      name: r.pick(["Class 5", "class 5", "Class 7", "Nursery", "Grade 8"]),
      stage: r.pick(["", "primary", "middle", "weird"]),
      sections: r.pick([
        "A",
        "A,B",
        "B",
        "C,D",
        "A\nB",
        "",
        Array.from({ length: 20 }, (_, n) => `S${n}`).join(","),
      ]),
      capacity: r.pick(["", "30", "40"]),
    })),
    have: CLASSES.filter(() => r.chance(0.6)).map((c) =>
      Object.assign({}, c, {
        position: 0,
        sections: r.pick([
          [],
          [{ name: "A" }],
          [{ name: "a" }, { name: "B" }],
          Array.from({ length: 25 }, (_, n) => ({ name: `T${n}` })),
        ]),
      }),
    ),
  }),
  (i) => ok(planClasses(mergeClasses(kept(i.raw, parseClassRow)), i.have)),
);
writeFixture(
  "bulk_refuse_repeats",
  `${SRC}/runner.ts`,
  (r) => ({
    values: Array.from({ length: r.int(0, 8) }, () =>
      r.pick(["Maths", " maths", "ART", "Art ", "", "  ", "Ünï", "ünï", "a{b}"]),
    ),
    used: ["art"].filter(() => r.chance(0.5)),
  }),
  (i) => {
    const out = refuseRepeats(
      i.values.map((value, n) => ({ line: n + 1, value })),
      (row) => row.value,
      new Set(i.used),
      (value) => `${value} is listed twice.`,
    );
    return ok({ kept: out.kept.map((row) => row.line), problems: out.problems });
  },
);
void rows;
