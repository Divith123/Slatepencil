import { type Noun, type Terms } from "@/lib/institution/terms";
import type { ImportField } from "../spreadsheet-import-panel";

/** What each kind of import is made of, shared by the kinds and the registry in `kinds.ts`. */
export type ImportKind =
  | "classes"
  | "subjects"
  | "guardians"
  | "fees"
  | "dues"
  | "enquiries"
  | "members"
  | "books"
  | "transport";

export interface KindField extends ImportField {
  /** A value for the template. */
  example: string;
  /** A value for a second template row, when it differs from the first. */
  second?: string;
}

export interface KindDefinition {
  kind: ImportKind;
  /** Under `api/school/import/`. */
  path: string;
  noun: Noun;
  /** The line under the panel's title: what this brings in and what it needs first. */
  intro: string;
  /** The most rows one file may hold; the server holds the same limit. */
  maxRows: number;
  /** A row needs one of these. */
  nameKeys: readonly string[];
  templateFile: string;
  fields: readonly KindField[];
}

export const field = (
  key: string,
  label: string,
  synonyms: readonly string[],
  example: string,
  second?: string,
): KindField => ({ key, label, synonyms: [label, ...synonyms], example, second });

/** Headings an accounts export gives to an amount of money. */
export const AMOUNT_HEADINGS = [
  "amount",
  "amt",
  "fee",
  "fees",
  "due",
  "balance",
  "outstanding",
  "pending",
  "total",
  "price",
];

/** The first of a list typed with commas: "Mathematics, English" gives "Mathematics". */
export const first = (list: string) => list.split(",")[0]?.trim() ?? list;
export const second = (list: string) => list.split(",")[1]?.trim() ?? "";

/** The shared admission-number field, in the institution's own words for it. */
export const admissionField = (terms: Terms): KindField =>
  field(
    "admissionNumber",
    terms.idNumber,
    [
      "admission number",
      "admission no",
      "adm no",
      "roll number",
      "roll no",
      "student id",
      "reg no",
      "registration number",
      "id",
    ],
    "A-1042",
    "A-1043",
  );
