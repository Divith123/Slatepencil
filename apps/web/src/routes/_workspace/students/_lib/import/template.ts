import type { Terms } from "@/lib/institution/terms";
import { csvText, type SheetFile } from "@/routes/_components/import/sheets/spreadsheet";
import { IMPORT_FIELDS, fieldLabel, type ImportKey } from "./fields";

/** The columns of the downloadable template: names split, no repeats of the full name column. */
const TEMPLATE_KEYS: ImportKey[] = [
  "firstName",
  "lastName",
  "admissionNumber",
  "gender",
  "dateOfBirth",
  "className",
  "sectionName",
  "guardianName",
  "guardianRelation",
  "guardianPhone",
  "guardianEmail",
];

const fields = TEMPLATE_KEYS.flatMap((key) => IMPORT_FIELDS.filter((field) => field.key === key));

const firstOf = (list: string, at = 0): string => list.split(",")[at]?.trim() ?? "";

/** A date of birth for someone of the age people in this kind of group usually are. */
function birthDate(day: string, terms: Terms, now: Date): string {
  return `${day}/${now.getFullYear() - terms.typicalAge}`;
}

/**
 * The spreadsheet to download and fill in, headed in the institution's own words, with example
 * rows that look like its own people: a Class 5 child at a school, a B.Com student at a college.
 */
export function templateRows(terms: Terms, now = new Date()): SheetFile {
  const first: Partial<Record<ImportKey, string>> = {
    dateOfBirth: birthDate("17/09", terms, now),
    className: terms.groupSample,
    sectionName: firstOf(terms.sectionExample),
  };
  const second: Record<ImportKey, string> = {
    fullName: "",
    firstName: "Ravi",
    lastName: "Shah",
    admissionNumber: "A-102",
    gender: "Male",
    dateOfBirth: birthDate("05/03", terms, now),
    admissionDate: "",
    address: "",
    className: terms.groupSample,
    sectionName: firstOf(terms.sectionExample, 1) || firstOf(terms.sectionExample),
    status: "",
    guardianName: "Meera Shah",
    guardianRelation: "Mother",
    guardianPhone: "99887 76655",
    guardianEmail: "",
  };
  return {
    headers: fields.map((field) => fieldLabel(field, terms)),
    rows: [
      fields.map((field) => first[field.key] ?? field.example),
      fields.map((field) => second[field.key]),
    ],
  };
}

/** The same template as CSV text. */
export function templateCsv(terms: Terms, now = new Date()): string {
  return csvText(templateRows(terms, now));
}
