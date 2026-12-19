/** A detail a spreadsheet column can fill: its key, and the headings people use for it. */
export interface ImportColumn {
  key: string;
  /** Headings people use for it, compared without case, spaces or punctuation. */
  synonyms: readonly string[];
}

export interface Sheet {
  headers: string[];
  /** The data rows, without the heading row. */
  rows: string[][];
  /** The line of the file each row came from, for messages; without it, row 0 is line 2. */
  lines?: number[];
}

/** The line a row had in the file. */
export const lineOf = (sheet: Sheet, index: number): number => sheet.lines?.[index] ?? index + 2;

/** Which column (by index) fills each field; `null` leaves the field out. */
export type Mapping = Record<string, number | null>;

const squash = (text: string) =>
  text
    .toLowerCase()
    .replace(/['’`]/g, "")
    .replace(/[^a-z0-9]+/g, " ")
    .trim();

/**
 * Guesses which column is which from the headings. Exact headings win; after that a heading that
 * contains a field's name is used for fields still empty. A column serves one field only.
 */
export function autoMap(headers: readonly string[], fields: readonly ImportColumn[]): Mapping {
  const mapping: Mapping = Object.fromEntries(fields.map((field) => [field.key, null]));
  const taken = new Set<number>();
  const spaced = headers.map(squash);

  /** `exact` compares without spaces, so "D.O.B" and "Adm. No" meet "dob" and "adm no". */
  const assign = (exact: boolean) => {
    for (const field of fields) {
      if (mapping[field.key] !== null) continue;
      const index = spaced.findIndex((heading, position) => {
        if (taken.has(position) || heading === "") return false;
        return field.synonyms.some((synonym) => {
          const wanted = squash(synonym);
          if (exact) return heading.replaceAll(" ", "") === wanted.replaceAll(" ", "");
          return (
            wanted.length >= 4 &&
            (` ${heading} `.includes(` ${wanted} `) || heading.startsWith(wanted))
          );
        });
      });
      if (index !== -1) {
        mapping[field.key] = index;
        taken.add(index);
      }
    }
  };

  assign(true);
  assign(false);
  return mapping;
}

/** The rows to send, with each field read from the column chosen for it. */
export function buildRows(
  sheet: Sheet,
  mapping: Mapping,
  fields: readonly ImportColumn[],
): Record<string, string | number>[] {
  return sheet.rows.map((cells, index) => {
    const row: Record<string, string | number> = { line: lineOf(sheet, index) };
    for (const field of fields) {
      const column = mapping[field.key];
      if (column === null || column === undefined) continue;
      const value = (cells[column] ?? "").trim();
      if (value !== "") row[field.key] = value;
    }
    return row;
  });
}

/** Whether the mapping gives every row a name: one of the given fields has a column. */
export const hasColumn = (mapping: Mapping, keys: readonly string[]): boolean =>
  keys.some((key) => mapping[key] !== null && mapping[key] !== undefined);
