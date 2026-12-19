import type { RowSelection } from "@/lib/lists/record-list";
import type { ReactNode } from "react";

interface GridOption {
  value: string;
  label: string;
}

/** How a cell is changed in place. Each saves the new value and rejects, with a message, when it is refused. */
export type GridEditor<Row> =
  | {
      kind: "text";
      /** What the field is called, for assistive technology: "First name". */
      label: string;
      value: (row: Row) => string;
      type?: "text" | "tel" | "email";
      /** Emptying the cell is allowed. Otherwise an empty entry puts the old text back. */
      clearable?: boolean;
      save: (row: Row, next: string) => Promise<void>;
    }
  | {
      kind: "select";
      label: string;
      value: (row: Row) => string | null;
      options: (row: Row) => readonly GridOption[];
      /** Adds a choice that empties the cell, such as "No section". */
      clearLabel?: string;
      save: (row: Row, next: string | null) => Promise<void>;
    }
  | {
      kind: "date";
      label: string;
      value: (row: Row) => string | null;
      clearable?: boolean;
      /** The latest day that may be picked, as `YYYY-MM-DD`. */
      maxDate?: string;
      save: (row: Row, next: string | null) => Promise<void>;
    };

type Tone = "primary" | "secondary" | "tertiary";

export interface GridColumn<Row> {
  id: string;
  label: string;
  icon: ReactNode;
  /** The width the column starts at, in pixels. */
  width: number;
  /** The column that names the row: pinned first, never hidden or moved, and the one that opens the record. */
  primary?: boolean;
  /** Always shown and never moved: for a column of buttons that must stay reachable. */
  locked?: boolean;
  /** Text colour; a function when it depends on the row, such as a voided entry. */
  tone?: Tone | ((row: Row) => Tone);
  /** The key the server sorts this column by. Leave out for a column that cannot be sorted. */
  sortKey?: string;
  render: (row: Row) => ReactNode;
  editor?: GridEditor<Row>;
  /** What the totals row shows under this column. */
  total?: (rows: readonly Row[]) => ReactNode;
}

/** Which way a table is sorted by a column. The sort is a column's key, with a leading "-" for descending. */
export function sortDirection(sort: string, key: string | undefined): "asc" | "desc" | undefined {
  if (!key) return undefined;
  if (sort === key) return "asc";
  if (sort === `-${key}`) return "desc";
  return undefined;
}

/** The choices for a sort picker: an ascending and a descending one for every sortable column. */
export function sortOptions<Row>(
  columns: readonly GridColumn<Row>[],
): { id: string; label: string }[] {
  return columns.flatMap((column) =>
    column.sortKey
      ? [
          { id: column.sortKey, label: `${column.label}, ascending` },
          { id: `-${column.sortKey}`, label: `${column.label}, descending` },
        ]
      : [],
  );
}

/** What a page gives a DataGrid: its columns and rows, and what opening, sorting and paging do. */
export interface DataGridProps<Row> {
  label: string;
  /** Names where the arrangement is kept; one per table. */
  storageKey: string;
  columns: readonly GridColumn<Row>[];
  rows: readonly Row[];
  /** What a row is called, for "Select Asha Rao" and "Open Asha Rao". */
  rowName: (row: Row) => string;
  selection?: RowSelection;
  /** Names the select-all box: "Select all students". */
  selectLabel?: string;
  openId?: string | null;
  onOpen?: (id: string) => void;
  /** Whether a row can be opened; a row that cannot has no Open chip and ignores a press. */
  openable?: (row: Row) => boolean;
  /** The order now: a column's sort key, with a leading "-" for descending. */
  sort?: string;
  /** The order when none was asked for; the heading shows no arrow for it. */
  defaultSort?: string;
  onSortChange?: (sort: string) => void;
  /** How many rows the whole list holds, which the totals row shows. */
  total?: number;
  /** What the rows are, in the totals row: "students". */
  noun?: string;
  hasMore?: boolean;
  onEndReached?: () => void;
  /**
   * The rows on show are being replaced, such as after a search or a filter. They stay in place,
   * dimmed and marked busy, until the new ones arrive, so the table never jumps or goes blank.
   */
  pending?: boolean;
  onAdd?: () => void;
  /**
   * Puts rows under headings. Rows that share a group must follow one another; a heading shows
   * where the group starts, with a count, and can fold the group away.
   */
  groupOf?: (row: Row) => { key: string; label: ReactNode };
  /** The groups folded away. */
  collapsed?: ReadonlySet<string>;
  onCollapsedChange?: (key: string, collapsed: boolean) => void;
}
