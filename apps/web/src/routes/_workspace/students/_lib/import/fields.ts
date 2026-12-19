import type { Terms } from "@/lib/institution/terms";

/** The details of a student a spreadsheet column can fill. */
export type ImportKey =
  | "fullName"
  | "firstName"
  | "lastName"
  | "admissionNumber"
  | "gender"
  | "dateOfBirth"
  | "admissionDate"
  | "address"
  | "className"
  | "sectionName"
  | "status"
  | "guardianName"
  | "guardianRelation"
  | "guardianPhone"
  | "guardianEmail";

export interface ImportField {
  key: ImportKey;
  label: string;
  /** Headings people use for it, compared without case, spaces or punctuation. */
  synonyms: string[];
  /** A value for the template and the preview. */
  example: string;
}

export const IMPORT_FIELDS: ImportField[] = [
  {
    key: "fullName",
    label: "Full name",
    synonyms: [
      "name",
      "full name",
      "student name",
      "name of student",
      "student",
      "pupil name",
      "pupil",
    ],
    example: "Asha Rao",
  },
  {
    key: "firstName",
    label: "First name",
    synonyms: ["first name", "firstname", "given name", "fname", "forename"],
    example: "Asha",
  },
  {
    key: "lastName",
    label: "Last name",
    synonyms: ["last name", "lastname", "surname", "family name", "lname"],
    example: "Rao",
  },
  {
    key: "admissionNumber",
    label: "Admission number",
    synonyms: [
      "admission number",
      "admission no",
      "admission",
      "adm no",
      "adm number",
      "admn no",
      "admission id",
      "student id",
      "roll number",
      "roll no",
      "enrolment number",
      "enrollment number",
      "enrolment no",
      "registration number",
      "reg no",
    ],
    example: "A-101",
  },
  { key: "gender", label: "Gender", synonyms: ["gender", "sex"], example: "Female" },
  {
    key: "dateOfBirth",
    label: "Date of birth",
    synonyms: ["date of birth", "dob", "birth date", "birthdate", "born"],
    example: "05/03/2014",
  },
  {
    key: "admissionDate",
    label: "Admission date",
    synonyms: [
      "admission date",
      "date of admission",
      "doa",
      "joining date",
      "joined",
      "enrolment date",
      "enrollment date",
      "date of enrolment",
      "date of enrollment",
      "date enrolled",
      "enrolled on",
      "admitted on",
    ],
    example: "01/06/2020",
  },
  {
    key: "address",
    label: "Address",
    synonyms: ["address", "residence", "home address"],
    example: "12 Park Road",
  },
  {
    key: "className",
    label: "Class",
    synonyms: [
      "class",
      "class name",
      "grade",
      "standard",
      "std",
      "programme",
      "program",
      "course",
      "year group",
      "degree",
    ],
    example: "Class 5",
  },
  {
    key: "sectionName",
    label: "Section",
    synonyms: ["section", "sec", "division", "div", "batch", "form", "cohort", "room"],
    example: "A",
  },
  {
    key: "status",
    label: "Status",
    synonyms: ["status", "student status", "current or former", "enrolment status"],
    example: "Current",
  },
  {
    key: "guardianName",
    label: "Guardian name",
    synonyms: [
      "guardian name",
      "guardian",
      "parent name",
      "parent",
      "parents name",
      "father name",
      "fathers name",
      "father",
      "mother name",
      "mothers name",
      "mother",
    ],
    example: "Ravi Rao",
  },
  {
    key: "guardianRelation",
    label: "Guardian relation",
    synonyms: ["relation", "relationship", "guardian relation", "parent relation"],
    example: "Father",
  },
  {
    key: "guardianPhone",
    label: "Guardian phone",
    synonyms: [
      "phone",
      "phone number",
      "mobile",
      "mobile no",
      "mobile number",
      "contact",
      "contact no",
      "contact number",
      "guardian phone",
      "guardian mobile",
      "parent phone",
      "parent mobile",
      "whatsapp",
    ],
    example: "98765 43210",
  },
  {
    key: "guardianEmail",
    label: "Guardian email",
    synonyms: ["email", "e mail", "email id", "guardian email", "parent email", "mail"],
    example: "ravi@example.com",
  },
];

/**
 * What a column is called on screen: the institution's own word where there is one, so a college
 * asks for the "Programme" and a coaching centre for the "Batch".
 */
export function fieldLabel(field: ImportField, terms: Terms): string {
  switch (field.key) {
    case "admissionNumber":
      return terms.idNumber;
    case "admissionDate":
      return terms.joined.replace(/ on$/, " date");
    case "className":
      return terms.group.one;
    case "sectionName":
      return terms.section.one;
    case "guardianName":
      return `${terms.guardian.one} name`;
    case "guardianRelation":
      return `${terms.guardian.one} relation`;
    case "guardianPhone":
      return `${terms.guardian.one} phone`;
    case "guardianEmail":
      return `${terms.guardian.one} email`;
    default:
      return field.label;
  }
}
