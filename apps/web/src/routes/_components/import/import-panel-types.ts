import type { ImportedBefore } from "@/lib/domain/data-records";

import { autoMap, type ImportColumn, type Mapping, type Sheet } from "./sheets/mapping";
import { sheetFrom, SpreadsheetError, type Workbook } from "./sheets/spreadsheet";

/** What the server says about a file it was asked to check or add. */
export interface ImportReport {
  dryRun: boolean;
  total: number;
  /** Rows that are fine and would be (or were) added. */
  valid: number;
  created: number;
  /** Rows for a record the school already has. Left as they are, and no problem. */
  alreadyThere?: number;
  errors: { line: number; message: string }[];
  /** More errors than are listed. */
  moreErrors: number;
  /** Groups the file names that do not exist yet, where the import can make them. */
  classesToCreate?: string[];
  /** For a file of classes: how many classes and sections it would add. */
  classesToAdd?: number;
  sectionsToAdd?: number;
  /** On a check, when this exact file was imported before. */
  importedBefore?: ImportedBefore | null;
}

/** What one request to the server asks: only a check, and whether a file imported before is meant. */
export interface ImportRequest {
  dryRun: boolean;
  repeat: boolean;
}

/** A detail a column can fill, with the name it is shown under. */
export interface ImportField extends ImportColumn {
  label: string;
}

/** A choice offered before importing, such as making the classes a file names but the school lacks. */
export interface ImportChoice {
  title: string;
  ariaLabel: string;
  defaultOn: boolean;
  /** The line under the title: what the choice does, given what the check found. */
  hint: (report: ImportReport | null) => string;
  /** What the made groups are called when the import is done: "Classes created". */
  madeLabel: string;
}

export const STEPS = ["Upload", "Match columns", "Review"] as const;
export const SKIP = "__skip__";

export type Stage =
  | { name: "upload" }
  | {
      name: "map";
      fileName: string;
      book: Workbook;
      sheetIndex: number;
      headerRow: number;
      /** Null when the chosen sheet and row give nothing to import; `problem` says why. */
      sheet: Sheet | null;
      problem: string | null;
      mapping: Mapping;
    }
  | {
      name: "review";
      fileName: string;
      sheet: Sheet;
      mapping: Mapping;
      book: Workbook;
      sheetIndex: number;
      headerRow: number;
    }
  | { name: "done"; created: number; skipped: number; alreadyThere: number; made: string[] };

/** The sheet a workbook gives for a choice of sheet and heading row, with the columns guessed. */
export function chosen(
  book: Workbook,
  sheetIndex: number,
  headerRow: number,
  fields: readonly ImportColumn[],
): Pick<Extract<Stage, { name: "map" }>, "sheet" | "problem" | "mapping"> {
  try {
    const sheet = sheetFrom(book.sheets[sheetIndex]?.table ?? [], headerRow);
    return { sheet, problem: null, mapping: autoMap(sheet.headers, fields) };
  } catch (failure) {
    return {
      sheet: null,
      problem:
        failure instanceof SpreadsheetError ? failure.message : "That sheet could not be read.",
      mapping: autoMap([], fields),
    };
  }
}

/** The first cells of a row, to show which row is which in a list of rows. */
const preview = (row: readonly string[] | undefined) =>
  (row ?? [])
    .filter((cell) => cell !== "")
    .slice(0, 4)
    .join(", ");

export function sampleOf(sheet: Sheet, column: number | null): string {
  if (column === null) return "";
  return sheet.rows.map((row) => row[column] ?? "").find((cell) => cell !== "") ?? "";
}

/** The rows that could hold the headings: the first few with anything in them, each shown by its first cells. */
export function headingRows(
  stage: Extract<Stage, { name: "map" }>,
): { at: number; label: string }[] {
  const table = stage.book.sheets[stage.sheetIndex]?.table ?? [];
  const rows = table
    .map((row, at) => ({ at, label: `Row ${at + 1}: ${preview(row)}` }))
    .filter((row) => !row.label.endsWith(": "))
    .slice(0, 8);
  return rows.some((row) => row.at === stage.headerRow)
    ? rows
    : [...rows, { at: stage.headerRow, label: `Row ${stage.headerRow + 1}` }];
}
