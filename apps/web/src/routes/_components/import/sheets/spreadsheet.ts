import Papa from "papaparse";

import type { Sheet } from "./mapping";

const MAX_FILE_BYTES = 5 * 1024 * 1024;
export const MAX_ROWS = 2000;

export class SpreadsheetError extends Error {}

const cellText = (value: unknown): string => {
  if (value === null || value === undefined) return "";
  if (value instanceof Date) return value.toISOString().slice(0, 10);
  return String(value).trim();
};

/** Every cell of a sheet as text, blank lines kept, so a row's place in the table is its line in the file. */
type Table = string[][];

/** A file read whole: each sheet of a workbook, or the one table of a CSV file. */
export interface Workbook {
  sheets: { name: string; table: Table }[];
}

const isBlank = (row: readonly string[]) => row.every((cell) => cell === "");
const filled = (row: readonly string[]) => row.filter((cell) => cell !== "").length;

const toTable = (rows: readonly (readonly unknown[])[]): Table =>
  rows.map((row) => row.map(cellText));

async function readCsv(file: File): Promise<Workbook> {
  const text = (await file.text()).replace(/^\uFEFF/, "");
  // The separator is found from the lines that have something in them: a blank line would hide it.
  const { delimiter } = Papa.parse<string[]>(text, { preview: 20, skipEmptyLines: "greedy" }).meta;
  const parsed = Papa.parse<string[]>(text, { delimiter, skipEmptyLines: false });
  return { sheets: [{ name: file.name, table: toTable(parsed.data) }] };
}

async function readXlsx(file: File): Promise<Workbook> {
  // Loaded when a workbook is chosen, so spreadsheets cost nothing until they are used.
  const { default: readExcel } = await import("read-excel-file/universal");
  const sheets = await readExcel(file);
  return { sheets: sheets.map((sheet) => ({ name: sheet.sheet, table: toTable(sheet.data) })) };
}

/**
 * Reads a CSV or Excel (.xlsx) file whole: every sheet, as text, with nothing dropped. Choosing
 * which sheet and which row holds the headings is left to the caller.
 */
export async function readWorkbook(file: File): Promise<Workbook> {
  if (file.size > MAX_FILE_BYTES) {
    throw new SpreadsheetError("That file is over 5 MB. Split it and import the parts.");
  }
  const name = file.name.toLowerCase();
  try {
    if (name.endsWith(".csv") || name.endsWith(".txt")) return await readCsv(file);
    if (name.endsWith(".xlsx")) return await readXlsx(file);
    if (name.endsWith(".xls")) {
      throw new SpreadsheetError("Old .xls files are not supported. Save it as .xlsx or .csv.");
    }
    throw new SpreadsheetError("Choose a .csv or .xlsx file.");
  } catch (failure) {
    if (failure instanceof SpreadsheetError) throw failure;
    throw new SpreadsheetError(
      "That file could not be read. Check that it is a valid spreadsheet.",
    );
  }
}

/**
 * The row that most likely holds the headings: the first with at least two filled cells, so a
 * title above the table ("Fee list 2026") is passed over; failing that, the first row with anything.
 */
export function guessHeaderRow(table: Table): number {
  const two = table.findIndex((row) => filled(row) >= 2);
  if (two !== -1) return two;
  const any = table.findIndex((row) => !isBlank(row));
  return any === -1 ? 0 : any;
}

/**
 * A sheet's headings and rows, taking `headerRow` (counted from 0) as the headings. Blank rows are
 * dropped, but each row keeps the line it had in the file, so a message about "line 14" is the line
 * the person sees in their spreadsheet.
 */
export function sheetFrom(table: Table, headerRow: number): Sheet {
  const headers = table[headerRow];
  if (!headers || isBlank(headers)) throw new SpreadsheetError("The file has no rows.");
  const rows: string[][] = [];
  const lines: number[] = [];
  table.slice(headerRow + 1).forEach((row, at) => {
    if (isBlank(row)) return;
    rows.push(row);
    lines.push(headerRow + at + 2);
  });
  if (rows.length === 0) throw new SpreadsheetError("The file has headings but no rows.");
  return { headers, rows, lines };
}

/**
 * Reads the first sheet of a CSV or Excel (.xlsx) file into headings and rows of text. `noun` is
 * what a row is, in the plural, for the message when there are too many ("students", "staff").
 */
export async function readSpreadsheet(file: File, noun = "rows"): Promise<Sheet> {
  const book = await readWorkbook(file);
  const table = book.sheets[0]?.table ?? [];
  const sheet = sheetFrom(table, guessHeaderRow(table));
  if (sheet.rows.length > MAX_ROWS) {
    throw new SpreadsheetError(
      `That file has ${sheet.rows.length} ${noun}. Import up to ${MAX_ROWS} at a time.`,
    );
  }
  return sheet;
}

/** Saves text as a file through the browser, with a byte order mark so Excel reads it as UTF-8. */
const downloadText = (filename: string, text: string): void => {
  const url = URL.createObjectURL(new Blob(["\uFEFF", text], { type: "text/csv;charset=utf-8" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  link.click();
  URL.revokeObjectURL(url);
};

/** A file's headings and rows, ready to be written out as CSV or Excel. */
export interface SheetFile {
  headers: string[];
  rows: (string | number | boolean | null)[][];
}

/**
 * Text a spreadsheet would run as a formula: it starts with `=` or `@`, a tab or a return, or with
 * `+` or `-` followed by anything but digits, spaces, brackets, dots and signs (a phone number or a
 * plain number is left as it is).
 */
const FORMULA_START = /^(?:[=@\t\r]|[+-](?![\d\s().+-]*$))/;

/** Options for writing a file out. */
export interface SheetWriteOptions {
  /** Put a quote before text a spreadsheet would run as a formula. For data people typed in. */
  escapeFormulae?: boolean;
}

/** The same headings and rows as CSV text, the way Excel reads it back with nothing lost. */
export function csvText(
  sheet: SheetFile,
  { escapeFormulae = false }: SheetWriteOptions = {},
): string {
  return Papa.unparse(
    { fields: sheet.headers, data: sheet.rows },
    escapeFormulae ? { escapeFormulae: FORMULA_START } : {},
  );
}
/** `students-template.csv` or `students-template.xlsx` as `students-template`. */
export const sheetBaseNameOf = (filename: string): string => filename.replace(/\.(csv|xlsx)$/i, "");

/**
 * Writes the headings and rows as a real Excel workbook and hands it to the browser to save.
 * Loaded when a download is asked for, so the writer costs nothing until it is used.
 */
const downloadXlsx = async (filename: string, sheet: SheetFile): Promise<void> => {
  const { default: writeXlsxFile } = await import("write-excel-file/browser");
  const rows = sheet.rows.map((row) =>
    Object.fromEntries(sheet.headers.map((header, column) => [header, row[column] ?? ""])),
  );
  type Row = (typeof rows)[number];
  await writeXlsxFile(rows, {
    columns: sheet.headers.map((header) => ({
      header,
      cell: (row: Row) => row[header],
    })),
  }).toFile(filename);
};

/** A table in the format chosen: a real .xlsx workbook, or a CSV Excel still opens. */
export async function downloadSheet(
  format: "xlsx" | "csv",
  baseName: string,
  sheet: SheetFile,
  options: SheetWriteOptions = {},
): Promise<void> {
  if (format === "csv") {
    downloadText(`${baseName}.csv`, csvText(sheet, options));
    return;
  }
  await downloadXlsx(`${baseName}.xlsx`, sheet);
}
