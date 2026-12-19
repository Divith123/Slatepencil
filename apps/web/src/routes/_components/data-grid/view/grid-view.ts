/**
 * How a person has arranged a table: which columns show, in what order, how wide. Everything here
 * is plain data in, plain data out, so it can be tested without a screen.
 */

export interface ColumnSpec {
  id: string;
  /** The width a column starts at, in pixels. */
  width: number;
  /** The column that names the row: always first, always shown. */
  primary?: boolean;
  /** A column that cannot be hidden or moved, such as the one holding a row's buttons. */
  locked?: boolean;
}

export interface GridView {
  /** Column ids in the order they were arranged; ids the person never moved are not listed. */
  order: string[];
  hidden: string[];
  widths: Record<string, number>;
}

const MIN_WIDTH = 56;
const MAX_WIDTH = 640;

export const EMPTY_VIEW: GridView = { order: [], hidden: [], widths: {} };

export const clampWidth = (width: number) =>
  Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, Math.round(width)));

const idsOf = (value: unknown): string[] =>
  Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : [];

/** Reads a saved arrangement, ignoring anything that is not what it expects. */
export function parseView(raw: string | null): GridView {
  if (!raw) return EMPTY_VIEW;
  try {
    const data: unknown = JSON.parse(raw);
    if (typeof data !== "object" || data === null) return EMPTY_VIEW;
    const { order, hidden, widths } = data as Record<string, unknown>;
    const sizes: Record<string, number> = {};
    if (typeof widths === "object" && widths !== null) {
      for (const [id, width] of Object.entries(widths)) {
        if (typeof width === "number" && Number.isFinite(width)) sizes[id] = clampWidth(width);
      }
    }
    return { order: idsOf(order), hidden: idsOf(hidden), widths: sizes };
  } catch {
    return EMPTY_VIEW;
  }
}

/** The columns in the order they should be shown: the name first, then the arranged ones, then the rest. */
function arranged<C extends ColumnSpec>(columns: readonly C[], view: GridView): C[] {
  const primary = columns.filter((column) => column.primary);
  const rest = columns.filter((column) => !column.primary);
  const position = (id: string) => {
    const at = view.order.indexOf(id);
    return at === -1 ? Number.MAX_SAFE_INTEGER : at;
  };
  // The sort is stable, so columns nobody moved keep the order they were declared in.
  return [...primary, ...rest.toSorted((a, b) => position(a.id) - position(b.id))];
}

export function visibleColumns<C extends ColumnSpec>(columns: readonly C[], view: GridView): C[] {
  return arranged(columns, view).filter(
    (column) => column.primary || column.locked || !view.hidden.includes(column.id),
  );
}

export function hiddenColumns<C extends ColumnSpec>(columns: readonly C[], view: GridView): C[] {
  return arranged(columns, view).filter(
    (column) => !column.primary && !column.locked && view.hidden.includes(column.id),
  );
}

export function widthOf(column: ColumnSpec, view: GridView): number {
  return clampWidth(view.widths[column.id] ?? column.width);
}

export function setWidth(view: GridView, id: string, width: number): GridView {
  return { ...view, widths: { ...view.widths, [id]: clampWidth(width) } };
}

export function resetWidth(view: GridView, id: string): GridView {
  const { [id]: _dropped, ...widths } = view.widths;
  return { ...view, widths };
}

/** Whether a column can move one place that way. The name stays first. */
export function canMove<C extends ColumnSpec>(
  columns: readonly C[],
  view: GridView,
  id: string,
  by: -1 | 1,
): boolean {
  const shown = visibleColumns(columns, view);
  const at = shown.findIndex((column) => column.id === id);
  if (at === -1 || shown[at]?.primary || shown[at]?.locked) return false;
  const target = at + by;
  // A locked column keeps its place, so nothing is moved over it.
  return target >= 1 && target < shown.length && !shown[target]?.locked;
}

/** Moves a column one place among the shown ones, saving the whole order so it stays put. */
export function moveColumn<C extends ColumnSpec>(
  columns: readonly C[],
  view: GridView,
  id: string,
  by: -1 | 1,
): GridView {
  if (!canMove(columns, view, id, by)) return view;
  const shown = visibleColumns(columns, view).filter((column) => !column.primary);
  const at = shown.findIndex((column) => column.id === id);
  const next = [...shown];
  const [moved] = next.splice(at, 1);
  if (!moved) return view;
  next.splice(at + by, 0, moved);
  const shownIds = next.map((column) => column.id);
  const others = arranged(columns, view)
    .filter((column) => !column.primary && !shownIds.includes(column.id))
    .map((column) => column.id);
  return { ...view, order: [...shownIds, ...others] };
}

export function hideColumn(view: GridView, id: string): GridView {
  return view.hidden.includes(id) ? view : { ...view, hidden: [...view.hidden, id] };
}

/** Shows a column again, at the end of the others. */
export function showColumn<C extends ColumnSpec>(
  columns: readonly C[],
  view: GridView,
  id: string,
): GridView {
  if (!view.hidden.includes(id)) return view;
  const rest = arranged(columns, view)
    .filter((column) => !column.primary && column.id !== id)
    .map((column) => column.id);
  return { ...view, hidden: view.hidden.filter((item) => item !== id), order: [...rest, id] };
}

export function isDefaultView(view: GridView): boolean {
  return (
    view.order.length === 0 && view.hidden.length === 0 && Object.keys(view.widths).length === 0
  );
}

/**
 * The `grid-template-columns` for the shown columns, each as wide as the person made it, then one
 * more that holds the add-column button and takes whatever room is left.
 */
export function trackTemplate<C extends ColumnSpec>(
  shown: readonly C[],
  view: GridView,
  selectable: boolean,
): string {
  const tracks = shown.map((column) => `${widthOf(column, view)}px`);
  return [...(selectable ? ["28px"] : []), ...tracks, "minmax(48px, 1fr)"].join(" ");
}

export type FocusMove =
  | "up"
  | "down"
  | "left"
  | "right"
  | "next"
  | "previous"
  | "start"
  | "end"
  | "top"
  | "bottom"
  | "pageUp"
  | "pageDown";

export interface CellPosition {
  row: number;
  col: number;
}

const PAGE = 10;

/** Where the keyboard goes from a cell. Stops at the edges; Tab wraps to the next or previous row. */
export function moveFocus(
  from: CellPosition,
  move: FocusMove,
  rows: number,
  cols: number,
): CellPosition {
  if (rows <= 0 || cols <= 0) return from;
  const lastRow = rows - 1;
  const lastCol = cols - 1;
  const row = Math.min(Math.max(from.row, 0), lastRow);
  const col = Math.min(Math.max(from.col, 0), lastCol);
  switch (move) {
    case "up":
      return { row: Math.max(0, row - 1), col };
    case "down":
      return { row: Math.min(lastRow, row + 1), col };
    case "left":
      return { row, col: Math.max(0, col - 1) };
    case "right":
      return { row, col: Math.min(lastCol, col + 1) };
    case "next":
      if (col < lastCol) return { row, col: col + 1 };
      return row < lastRow ? { row: row + 1, col: 0 } : { row, col };
    case "previous":
      if (col > 0) return { row, col: col - 1 };
      return row > 0 ? { row: row - 1, col: lastCol } : { row, col };
    case "start":
      return { row, col: 0 };
    case "end":
      return { row, col: lastCol };
    case "top":
      return { row: 0, col };
    case "bottom":
      return { row: lastRow, col };
    case "pageUp":
      return { row: Math.max(0, row - PAGE), col };
    case "pageDown":
      return { row: Math.min(lastRow, row + PAGE), col };
  }
}

/** The move a key asks for, or null when the key does nothing to the grid. */
export function moveForKey(key: string, shift: boolean, meta: boolean): FocusMove | null {
  switch (key) {
    case "ArrowUp":
      return meta ? "top" : "up";
    case "ArrowDown":
      return meta ? "bottom" : "down";
    case "ArrowLeft":
      return meta ? "start" : "left";
    case "ArrowRight":
      return meta ? "end" : "right";
    case "Tab":
      return shift ? "previous" : "next";
    case "Home":
      return meta ? "top" : "start";
    case "End":
      return meta ? "bottom" : "end";
    case "PageUp":
      return "pageUp";
    case "PageDown":
      return "pageDown";
    default:
      return null;
  }
}

/** The ids from one row to another, both included, whichever is higher. */
export function idsBetween(ids: readonly string[], from: string, to: string): string[] {
  const a = ids.indexOf(from);
  const b = ids.indexOf(to);
  if (a === -1 || b === -1) return b === -1 ? [] : [to];
  return ids.slice(Math.min(a, b), Math.max(a, b) + 1);
}

/** Whether a key press should start typing into a cell: a single printable character, no shortcut. */
export function startsTyping(key: string, ctrl: boolean, meta: boolean, alt: boolean): boolean {
  return key.length === 1 && !ctrl && !meta && !alt && key !== " ";
}
