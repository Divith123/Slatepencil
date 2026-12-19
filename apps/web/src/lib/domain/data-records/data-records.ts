/**
 * What the API and the web app agree on for downloading an institution's records: which lists
 * there are, what a download looks like, and how its contents are fingerprinted so the browser
 * can confirm it received exactly what the server read.
 */

/** The lists an institution can download, in the order they are shown. */
export const EXPORT_DATASETS = [
  "students",
  "guardians",
  "staff",
  "classes",
  "fee-structure",
  "fee-dues",
  "accounting-journal",
  "books",
] as const;

export type ExportDatasetId = (typeof EXPORT_DATASETS)[number];

/** One value in a downloaded table. Dates are `YYYY-MM-DD`; money is in whole currency units. */
export type ExportCell = string | number | null;

/** A list the person may download, and how many rows it holds now. */
export interface ExportCatalogueEntry {
  dataset: ExportDatasetId;
  rows: number;
}

/** One finished download, as the history shows it. */
export interface ExportLogEntry {
  id: string;
  dataset: ExportDatasetId;
  rowCount: number;
  checksum: string;
  byName: string;
  /** The date it happened on in the institution's time zone, `YYYY-MM-DD`. */
  on: string;
  /** The time of day there, `HH:MM`. */
  time: string;
}

/** A whole list, read from one moment of the database. */
export interface ExportPayload {
  dataset: ExportDatasetId;
  columns: string[];
  rows: ExportCell[][];
  /** How many rows the database held when the list was read. It equals `rows.length`. */
  rowCount: number;
  /** SHA-256 in hex of `canonicalExport(columns, rows)`. */
  checksum: string;
  /** The date of the download in the institution's time zone, `YYYY-MM-DD`. */
  exportedOn: string;
  /** The id of this download in the history. */
  exportId: string;
}

/** The exact text both sides fingerprint. The same function must run on both, so it lives here. */
export function canonicalExport(columns: readonly string[], rows: readonly ExportCell[][]): string {
  return JSON.stringify({ columns, rows });
}

/** The most rows one download holds; a longer list is refused rather than cut short. */
export const MAX_EXPORT_ROWS = 50_000;

/**
 * The spreadsheet imports that add records and are kept in the import log. Inviting people is not
 * one of them: an invitation is an access change and goes into the security log instead.
 */
export const IMPORT_KINDS = [
  "students",
  "guardians",
  "staff",
  "classes",
  "subjects",
  "fees",
  "dues",
  "enquiries",
  "books",
  "transport",
] as const;

export type ImportKind = (typeof IMPORT_KINDS)[number];

/** One import that added records, as the history shows it. */
export interface ImportLogEntry {
  id: string;
  kind: ImportKind;
  /** Rows in the file. */
  rowCount: number;
  /** Records the import added, confirmed by the database. */
  created: number;
  /** Rows for records the institution already had, left as they were. */
  alreadyThere: number;
  /** Rows left out because something was wrong with them. */
  leftOut: number;
  /** SHA-256 in hex of the rows as they were sent. */
  checksum: string;
  byName: string;
  on: string;
  time: string;
}

/** What the API says when the exact same file was imported before, so it is not added twice. */
export interface ImportedBefore {
  created: number;
  byName: string;
  on: string;
  time: string;
}

/**
 * One rehearsal of bringing a list back: the list as it is now, run through its own import as a
 * trial. Every list that can be downloaded has an import. The check passes when every row would be
 * recognised as a record the institution already has, which means a file downloaded now could be
 * brought back without losing or doubling anything.
 */
export interface RestoreCheckEntry {
  id: string;
  dataset: ExportDatasetId;
  rowCount: number;
  /** Rows the import would add as new records: each is a record a restore could duplicate. */
  wouldAdd: number;
  /** Rows the import would refuse: each is a record a restore would lose. */
  wouldRefuse: number;
  passed: boolean;
  /** The first problems, by the line they would have in the downloaded file. */
  findings: { line: number; message: string }[];
  /** SHA-256 of the list as it was checked, the same fingerprint a download of it would carry. */
  checksum: string;
  byName: string;
  on: string;
  time: string;
}
