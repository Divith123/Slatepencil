import type { Terms } from "@/lib/institution/terms";
import { csvText, type SheetFile } from "@/routes/_components/import/sheets/spreadsheet";
import { categoryLabel } from "../format";
import { STAFF_IMPORT_FIELDS, type StaffImportKey } from "./fields";

/** The columns of the downloadable template: names split, so there is no separate full name. */
const TEMPLATE_KEYS: StaffImportKey[] = [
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
  "qualification",
  "status",
];

const fields = TEMPLATE_KEYS.flatMap((key) =>
  STAFF_IMPORT_FIELDS.filter((field) => field.key === key),
);

/**
 * The spreadsheet to download and fill in. The type of work is written in the institution's own
 * word for who teaches: a teacher, a lecturer, a trainer.
 */
export function staffTemplateRows(terms: Terms): SheetFile {
  const example = fields.map((field) =>
    field.key === "category" ? categoryLabel("teaching", terms) : field.example,
  );
  const second: Record<StaffImportKey, string> = {
    fullName: "",
    firstName: "Rohan",
    lastName: "Das",
    employeeId: "A-002",
    category: categoryLabel("administrative", terms),
    designation: "Accountant",
    department: "Administration",
    gender: "Male",
    dateOfBirth: "",
    joinedOn: "",
    phone: "",
    email: "",
    address: "",
    qualification: "",
    status: "Active",
  };
  return {
    headers: fields.map((field) => field.label),
    rows: [example, TEMPLATE_KEYS.map((key) => second[key])],
  };
}

/** The same template as CSV text. */
export function staffTemplateCsv(terms: Terms): string {
  return csvText(staffTemplateRows(terms));
}
