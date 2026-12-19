import { lineOf, type Sheet } from "./mapping";
import { csvText, type SheetFile } from "./spreadsheet";

/**
 * The rows a check found fault with, as a table to fix and bring back: what is wrong in the
 * first column, then the row exactly as it was in the file. A row is found by its line in the
 * file. A problem about no line in particular (`line` 0) is kept with empty cells.
 */
export function problemsRows(
  sheet: Sheet,
  problems: readonly { line: number; message: string }[],
): SheetFile {
  const rows = problems.map((problem) => {
    const at = sheet.rows.findIndex((_, index) => lineOf(sheet, index) === problem.line);
    const row = at === -1 ? undefined : sheet.rows[at];
    return [problem.message, ...sheet.headers.map((_, column) => row?.[column] ?? "")];
  });
  return { headers: ["What to fix", ...sheet.headers], rows };
}

/** The same rows as CSV text. */
export function problemsCsv(
  sheet: Sheet,
  problems: readonly { line: number; message: string }[],
): string {
  return csvText(problemsRows(sheet, problems));
}
