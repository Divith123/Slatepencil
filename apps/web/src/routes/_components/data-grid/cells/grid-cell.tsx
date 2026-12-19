import { useState, type ReactNode, type SyntheticEvent } from "react";

import { RecordTable } from "@repo/ui";

import { CellEditor, type CellEditorProps } from "./cell-editors";
import type { GridColumn } from "../grid-types";

/** The key a cell is found by in the page, `data-cell="row/column"`. */
export const cellKey = (rowId: string, colId: string) => `${rowId}/${colId}`;

/**
 * A menu or calendar opened from a cell is drawn elsewhere on the page, but its events still
 * travel up through the cell. Only what happens in the cell itself counts as a press on it.
 */
const own = (event: SyntheticEvent) => event.currentTarget.contains(event.target as Node);

export function GridCell<Row>({
  rowId,
  column,
  tone,
  focused,
  editing,
  onFocus,
  onPointerDown,
  onPress,
  onDoubleClick,
  chip,
  editor,
  content,
}: {
  rowId: string;
  column: GridColumn<Row>;
  tone: "primary" | "secondary" | "tertiary" | undefined;
  focused: boolean;
  editing: boolean;
  onFocus: () => void;
  onPointerDown: () => void;
  onPress: () => void;
  onDoubleClick: () => void;
  chip: ReactNode;
  /** What the editor needs, or null while the cell is not being changed. The cell supplies the anchor. */
  editor: Omit<CellEditorProps<Row>, "anchor"> | null;
  content: ReactNode;
}) {
  const [node, setNode] = useState<HTMLElement | null>(null);
  return (
    <RecordTable.Cell
      ref={setNode}
      data-cell={cellKey(rowId, column.id)}
      tabIndex={focused ? 0 : -1}
      pinned={column.primary}
      tone={tone}
      focused={focused}
      editing={editing}
      className={column.primary ? "slatepencil-gap_2" : undefined}
      onFocus={(event) => own(event) && onFocus()}
      onPointerDown={(event) => own(event) && onPointerDown()}
      onClick={(event) => own(event) && onPress()}
      onDoubleClick={(event) => own(event) && onDoubleClick()}
    >
      {editing && column.editor?.kind === "text" ? (
        editor ? (
          <CellEditor {...editor} anchor={node} />
        ) : null
      ) : (
        <>
          {content}
          {editing ? null : chip}
          {editor ? <CellEditor {...editor} anchor={node} /> : null}
        </>
      )}
    </RecordTable.Cell>
  );
}

/** How many rows each group has, for the count beside its heading. */
export function countGroups<Row>(
  rows: readonly Row[],
  groupOf: ((row: Row) => { key: string }) | undefined,
): Map<string, number> {
  const sizes = new Map<string, number>();
  if (groupOf)
    for (const row of rows) sizes.set(groupOf(row).key, (sizes.get(groupOf(row).key) ?? 0) + 1);
  return sizes;
}

/** The sort a heading asks for: its key, the key reversed, or the list's own order again. */
export function sortFor(
  sortKey: string,
  direction: "asc" | "desc" | null,
  defaultSort: string | undefined,
): string {
  if (direction === null) return defaultSort ?? "";
  return direction === "desc" ? `-${sortKey}` : sortKey;
}

/** The last row: how many there are under the first column, and each column's own total. */
export function GridFooter<Row>({
  columns,
  rows,
  total,
  noun,
  selectable,
}: {
  columns: readonly GridColumn<Row>[];
  rows: readonly Row[];
  total: number;
  noun: string | undefined;
  selectable: boolean;
}) {
  return (
    <RecordTable.FooterRow>
      {selectable ? <RecordTable.FooterCell /> : null}
      {columns.map((column) => (
        <RecordTable.FooterCell key={column.id} pinned={column.primary}>
          {column.primary
            ? `${total.toLocaleString("en-US")}${noun ? ` ${noun}` : ""}`
            : (column.total?.(rows) ?? null)}
        </RecordTable.FooterCell>
      ))}
      <RecordTable.FooterCell />
    </RecordTable.FooterRow>
  );
}
