import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const grading = await import("../legacy/src/exams/grading.ts");
const { parseMarks } = await import("../legacy/src/exams/marks-input.ts");
const results = await import("../legacy/src/exams/results.ts");
const childResult = await import("../legacy/src/exams/child-result.ts");

const SCALES = ["letter", "points10", "gpa4", "percent"] as const;
const COUNTRIES = ["US", "us", "CA", "IN", "in", "GB", "", "ß", "Ca", "PK"];
const KINDS = ["school", "college", "university", "", "academy"];

const scale = (r: Rng) => r.pick(SCALES);
const percent = (r: Rng): number =>
  r.chance(0.4)
    ? r.pick([
        0, 32.99, 33, 40, 40.01, 41, 50, 59.99, 60, 89.999, 90, 93, 99.99, 100, 91, 87, 100.01,
      ])
    : r.int(0, 10000) / 100;

const RAW = [
  "",
  " ",
  "0",
  "7",
  "7.5",
  "7,5",
  "7.25",
  "7.255",
  "007",
  "12,5,5",
  "A",
  "a",
  " ab ",
  "ABS",
  "Absent",
  "absent ",
  "absence",
  "-3",
  "+3",
  "1e2",
  ".5",
  "5.",
  "NaN",
  "Infinity",
  "ten",
  "99999999999999999999999",
  "100",
  "100.01",
  "1000.5",
  "\u00a0 8 \u2028",
  "٣",
  "x".repeat(40),
];
const RAW_NUMBERS = [
  0,
  1,
  7,
  7.5,
  7.25,
  7.255,
  0.1,
  100,
  100.5,
  99.99,
  1e-7,
  0.000001,
  1.5e-7,
  1e21,
  1e20,
  123456789.123,
  2 ** 40,
  1234567890123456800000,
  1e300,
  5e-324,
];
const rawValue = (r: Rng): unknown =>
  r.chance(0.55) ? r.pick(RAW) : r.chance(0.7) ? r.pick(RAW_NUMBERS) : r.pick([null, true, false]);

interface Paper {
  id: string;
  maxMarks: number;
  passMarks: number;
}

function papers(r: Rng): Paper[] {
  const count = r.pick([0, 1, 1, 2, 3, 4, 5]);
  return Array.from({ length: count }, (_, at) => {
    const maxMarks = r.pick([1, 10, 20, 25, 30, 50, 80, 100, 100, 100, 1000]);
    return { id: `p${at}`, maxMarks, passMarks: r.int(0, maxMarks) };
  });
}

type Cell = { marks: number | null; absent: boolean };

function marksFor(
  r: Rng,
  list: readonly Paper[],
  students: readonly string[],
): Record<string, Cell> {
  const marks: Record<string, Cell> = {};
  const fill = r.pick([0.3, 0.7, 0.9, 1, 1]);
  for (const student of students) {
    for (const paper of list) {
      if (!r.chance(fill)) continue;
      const roll = r.next();
      const value =
        roll < 0.08
          ? null
          : roll < 0.2
            ? paper.passMarks
            : roll < 0.3
              ? paper.maxMarks
              : Math.round(r.next() * paper.maxMarks * 100) / 100;
      marks[`${student}:${paper.id}`] =
        value === null ? { marks: null, absent: true } : { marks: value, absent: false };
    }
  }
  return marks;
}

const studentIds = (r: Rng): string[] =>
  Array.from({ length: r.pick([0, 1, 2, 3, 5, 8, 12]) }, (_, at) => `s${at}`);

type Op = "grade" | "defaults" | "scales" | "parse" | "results" | "entries";

writeFixture(
  "exams_rules",
  "legacy/src/exams/{grading,marks-input,results,child-result}.ts",
  (r) => {
    const op = r.pick<Op>([
      "grade",
      "defaults",
      "scales",
      "parse",
      "parse",
      "results",
      "results",
      "entries",
      "entries",
      "entries",
    ]);
    if (op === "grade") return { op, percent: percent(r), scale: scale(r) };
    if (op === "defaults")
      return {
        op,
        kind: r.pick(KINDS),
        country: r.pick(COUNTRIES),
        max: r.int(1, 1000),
        scale: scale(r),
      };
    if (op === "scales") return { op };
    if (op === "parse") {
      const raw = rawValue(r);
      return r.chance(0.1)
        ? { op, max: r.pick([1, 10, 100, 1000]) }
        : { op, raw, max: r.pick([1, 10, 100, 1000]) };
    }
    if (op === "results") {
      const list = papers(r);
      const students = studentIds(r);
      return { op, papers: list, students, marks: marksFor(r, list, students), scale: scale(r) };
    }
    const students = studentIds(r);
    const sheets = Array.from({ length: r.pick([0, 1, 2, 2, 3, 3, 4]) }, (_, at) => {
      const list = papers(r).map((paper) =>
        Object.assign({}, paper, { subjectName: `Subject ${at}-${paper.id}` }),
      );
      return { exam: `e${at}`, scale: scale(r), papers: list, marks: marksFor(r, list, students) };
    });
    return {
      op,
      students,
      sheets,
      student: r.chance(0.9) ? r.pick(students.length ? students : ["s0"]) : "ghost",
    };
  },
  (i: Record<string, any>) => {
    switch (i.op) {
      case "grade":
        return grading.gradeOf(i.percent, i.scale);
      case "defaults":
        return {
          scale: grading.defaultScale(i.kind, i.country),
          pass: grading.defaultPassMarks(i.max, i.scale),
          percent: grading.defaultPassPercent(i.scale),
        };
      case "scales":
        return grading.allScales();
      case "parse":
        return parseMarks(i.raw, i.max);
      case "results": {
        const computed = results.computeResults(
          i.papers,
          i.students,
          (student: string, paper: string) => i.marks[`${student}:${paper}`],
          i.scale,
        );
        const entered = Object.keys(i.marks).filter((key) => {
          const [student, paper] = key.split(":");
          return i.students.includes(student) && i.papers.some((p: Paper) => p.id === paper);
        }).length;
        return {
          results: computed,
          summary: results.summarise(computed),
          why: results.whyNotPublish(
            i.papers.length,
            i.students.length,
            i.papers.length * i.students.length - entered,
          ),
        };
      }
      default: {
        const entries = [];
        for (const sheet of i.sheets) {
          const computed = results.computeResults(
            sheet.papers,
            i.students,
            (student: string, paper: string) => sheet.marks[`${student}:${paper}`],
            sheet.scale,
          );
          const built = {
            papers: sheet.papers.map((p: Paper & { subjectName: string }) => ({
              ...p,
              subjectName: p.subjectName,
            })),
            results: computed.map((row: { studentId: string }) => ({
              ...row,
              marks: Object.fromEntries(
                sheet.papers.flatMap((p: Paper) => {
                  const cell = sheet.marks[`${row.studentId}:${p.id}`];
                  return cell ? [[p.id, cell]] : [];
                }),
              ),
            })),
            summary: results.summarise(computed),
          };
          const brief = {
            id: sheet.exam,
            yearId: "y1",
            name: `Exam ${sheet.exam}`,
            startDate: null,
            endDate: null,
            gradeScale: sheet.scale,
          };
          const found = childResult.entryOf(brief as never, built as never, i.student);
          if (found) entries.push(found);
        }
        // report-cards.service.ts `overview`: the figure beside a student, inline in the legacy.
        const firstFinished = entries.find((entry) => entry.passed !== null);
        const cardPercent =
          childResult.overallOf(entries)?.percent ?? firstFinished?.percent ?? null;
        return { entries, overall: childResult.overallOf(entries), cardPercent };
      }
    }
  },
  600,
);
