import { type useRender } from "@base-ui/react/use-render";
import { type ComponentPropsWithRef, type ReactNode } from "react";

export type RecordTableRootProps = Omit<ComponentPropsWithRef<"div">, "children"> & {
  /**
   * Width of every column as a CSS `grid-template-columns` value. Start with `"28px"` when rows
   * can be selected, then one entry per field, for example `"28px 220px 140px minmax(160px, 1fr)"`.
   */
  columns: string;
  /**
   * Whether the first column is the selection checkbox. Leave it off for a list whose rows cannot
   * be ticked, and start `columns` with the first field instead; the pinned field then sits at the edge.
   */
  selectable?: boolean;
  children: ReactNode;
};

export type RecordTableRowProps = useRender.ComponentProps<"div"> & {
  /** Ticked by the selection column; tints the row. */
  selected?: boolean;
  /** The row whose record is open beside the table; tints the row and outlines it. */
  active?: boolean;
};

export type RecordTableCellProps = ComponentPropsWithRef<"div"> & {
  /** Text colour. Cells read as primary text; use `secondary` or `tertiary` for quieter fields. */
  tone?: "primary" | "secondary" | "tertiary";
  /** Keeps the cell at the left edge while the table scrolls sideways. Use on the first field. */
  pinned?: boolean;
  /** The cell the keyboard is on: outlined, so arrow keys have somewhere to be seen. */
  focused?: boolean;
  /** The cell is being changed in place: it lifts above its neighbours and may grow past its own edge. */
  editing?: boolean;
};

export type RecordTableSelectCellProps = Omit<
  ComponentPropsWithRef<"div">,
  "children" | "onChange"
> & {
  checked: boolean;
  /** Shows the dash of a partial selection; for the header's select-all box. */
  indeterminate?: boolean;
  onCheckedChange: () => void;
  /** Names the checkbox: "Select Item 5", "Select all items". */
  label: string;
};

export type RecordTableHeaderCellProps = ComponentPropsWithRef<"div"> & {
  /** Icon naming the kind of field, shown before the label. */
  icon?: ReactNode;
  /** Keeps the heading at the left edge while the table scrolls sideways. Use on the first field. */
  pinned?: boolean;
  /** The heading answers the pointer: it tints on hover and shows a pointer. Use when it opens a menu. */
  interactive?: boolean;
  /** The table is ordered by this field, and which way. Shows an arrow after the label. */
  sorted?: "asc" | "desc";
  /**
   * Adds a handle on the heading's far edge that drags the column wider or narrower. Called with the
   * new width in pixels as the pointer moves; the handle also answers the arrow keys.
   */
  onResize?: (width: number) => void;
  /** The pointer was let go, or a key was released: the width is settled. */
  onResizeEnd?: () => void;
  /** Double-clicking the handle: give the column back its own width. */
  onResizeReset?: () => void;
  /** The narrowest the column may be dragged to, in pixels. 56 when left out. */
  minWidth?: number;
};

export type RecordTableGroupRowProps = Omit<ComponentPropsWithRef<"div">, "onToggle"> & {
  /** What the group is, usually a `Tag`. */
  label: ReactNode;
  /** How many records the group holds. */
  count: number;
  collapsed?: boolean;
  onCollapsedChange?: (collapsed: boolean) => void;
};

export type RecordTableAddRowProps = ComponentPropsWithRef<"button">;

export type RecordTableFooterCellProps = ComponentPropsWithRef<"div"> & {
  /** Keeps the cell at the left edge while the table scrolls sideways. Use under the first field. */
  pinned?: boolean;
};

export type RecordTableOpenChipProps = ComponentPropsWithRef<"button"> & {
  /** Names what opens: "Open Asha Rao". */
  label: string;
};
