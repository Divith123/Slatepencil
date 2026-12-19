import { cx } from "@repo/ui/class-names";
import {
  Fragment,
  useCallback,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
  type MouseEvent,
} from "react";

import { RecordTable, useIsMobile } from "@repo/ui";

import { EndSentinel } from "@/routes/_components/lists/states/end-sentinel";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { type AfterEdit } from "./cells/cell-editors";
import { GridCell, GridFooter, cellKey, countGroups, sortFor } from "./cells/grid-cell";
import { AddColumnHeader, GridHeaderCell } from "./cells/grid-header-cell";
import { sortDirection, type DataGridProps, type GridColumn } from "./grid-types";
import { idsBetween, moveFocus, moveForKey, startsTyping } from "./view/grid-view";
import { useGridView } from "./view/use-grid-view";

interface Position {
  rowId: string;
  colId: string;
}

interface Editing extends Position {
  /** The character that opened the editor, if the person simply started typing. */
  seed: string | null;
}

/**
 * A table the way people expect one to work: the cursor moves with the arrow keys, Enter or a
 * second press changes a cell in place, headings sort, move, hide and resize their columns, and
 * the arrangement is remembered. The page decides what the columns are and what saving does.
 */
export function DataGrid<Row extends { id: string }>({
  label,
  storageKey,
  columns,
  rows,
  rowName,
  selection,
  selectLabel,
  openId,
  onOpen,
  openable,
  sort,
  defaultSort,
  onSortChange,
  total,
  noun,
  hasMore,
  onEndReached,
  pending = false,
  onAdd,
  groupOf,
  collapsed,
  onCollapsedChange,
}: DataGridProps<Row>) {
  const grid = useGridView(storageKey, columns);
  const isMobile = useIsMobile();
  const fail = useFailureToast();
  const root = useRef<HTMLDivElement>(null);
  const [focus, setFocus] = useState<Position | null>(null);
  const [editing, setEditing] = useState<Editing | null>(null);
  const anchorRow = useRef<string | null>(null);
  const shiftHeld = useRef(false);
  const wasFocused = useRef(false);

  const selectable = selection !== undefined;
  const shown = grid.shown as readonly GridColumn<Row>[];
  // The cursor moves over what is on show: a folded group's rows are not reachable.
  const visible = useMemo(
    () => (groupOf && collapsed ? rows.filter((row) => !collapsed.has(groupOf(row).key)) : rows),
    [rows, groupOf, collapsed],
  );
  const groupSizes = useMemo(() => countGroups(rows, groupOf), [rows, groupOf]);
  const ids = useMemo(() => visible.map((row) => row.id), [visible]);
  const order = sort ?? defaultSort ?? "";
  const open = (row: Row) => {
    if (onOpen && (openable?.(row) ?? true)) onOpen(row.id);
  };
  const canSort = onSortChange !== undefined;

  const cellElement = useCallback(
    (rowId: string, colId: string) =>
      root.current?.querySelector<HTMLElement>(
        `[data-cell="${CSS.escape(cellKey(rowId, colId))}"]`,
      ) ?? null,
    [],
  );

  const focusCell = useCallback(
    (rowId: string, colId: string) => {
      // The cell may not exist until the table has drawn what was just changed.
      requestAnimationFrame(() => cellElement(rowId, colId)?.focus());
    },
    [cellElement],
  );

  function startEditing(row: Row, column: GridColumn<Row>, seed: string | null = null) {
    if (!column.editor || isMobile) return;
    setEditing({ rowId: row.id, colId: column.id, seed });
  }

  async function commit(row: Row, column: GridColumn<Row>, value: string | null, then: AfterEdit) {
    const editor = column.editor;
    setEditing(null);
    moveAfter(row, column, then);
    if (!editor) return;
    try {
      if (editor.kind === "text") await editor.save(row, value ?? "");
      else await editor.save(row, value);
    } catch (failure) {
      fail(failure);
    }
  }

  function moveAfter(row: Row, column: GridColumn<Row>, then: AfterEdit) {
    const rowAt = ids.indexOf(row.id);
    const colAt = shown.findIndex((item) => item.id === column.id);
    if (then === "stay") return focusCell(row.id, column.id);
    const next = moveFocus(
      { row: rowAt, col: colAt },
      then === "down" ? "down" : then,
      ids.length,
      shown.length,
    );
    const target = ids[next.row];
    const targetColumn = shown[next.col];
    if (target && targetColumn) focusCell(target, targetColumn.id);
  }

  function handleKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (editing) return;
    const element = (event.target as HTMLElement).closest<HTMLElement>("[data-cell]");
    if (!element || !focus) return;
    const rowAt = ids.indexOf(focus.rowId);
    const colAt = shown.findIndex((column) => column.id === focus.colId);
    const row = visible[rowAt];
    const column = shown[colAt];
    if (!row || !column) return;

    const move = moveForKey(event.key, event.shiftKey, event.metaKey || event.ctrlKey);
    if (move) {
      const next = moveFocus({ row: rowAt, col: colAt }, move, ids.length, shown.length);
      // Tab at the very end leaves the table, as it should.
      if (next.row === rowAt && next.col === colAt) {
        if (event.key !== "Tab") event.preventDefault();
        return;
      }
      event.preventDefault();
      const targetRow = ids[next.row];
      const targetColumn = shown[next.col];
      if (targetRow && targetColumn) cellElement(targetRow, targetColumn.id)?.focus();
      return;
    }

    if (event.key === "Enter") {
      event.preventDefault();
      if (column.primary) open(row);
      else startEditing(row, column);
    } else if (event.key === "F2") {
      event.preventDefault();
      startEditing(row, column);
    } else if (event.key === " " && selection) {
      event.preventDefault();
      selection.onToggle(row.id);
      anchorRow.current = row.id;
    } else if (event.key === "Escape") {
      setFocus(null);
      (document.activeElement as HTMLElement | null)?.blur();
    } else if (
      (event.key === "Backspace" || event.key === "Delete") &&
      column.editor &&
      !isMobile &&
      ((column.editor.kind === "select" && column.editor.clearLabel) ||
        (column.editor.kind !== "select" && column.editor.clearable))
    ) {
      event.preventDefault();
      void commit(row, column, column.editor.kind === "text" ? "" : null, "stay");
    } else if (
      column.editor?.kind === "text" &&
      startsTyping(event.key, event.ctrlKey, event.metaKey, event.altKey)
    ) {
      event.preventDefault();
      startEditing(row, column, event.key);
    }
  }

  function pressCell(row: Row, column: GridColumn<Row>) {
    if (isMobile || column.primary) {
      open(row);
      return;
    }
    // A press on the cell that already had the cursor is the second press: change it.
    if (wasFocused.current) startEditing(row, column);
  }

  function toggleRow(id: string) {
    if (!selection) return;
    if (shiftHeld.current && anchorRow.current && anchorRow.current !== id) {
      selection.onSelectMany(idsBetween(ids, anchorRow.current, id));
    } else {
      selection.onToggle(id);
    }
    anchorRow.current = id;
  }

  const templates = grid.template(selectable);
  const filler = <RecordTable.Cell aria-hidden />;

  return (
    <RecordTable.Root
      ref={root}
      aria-label={label}
      aria-busy={pending || undefined}
      className={cx(
        "slatepencil-trs-prop_opacity slatepencil-trs-tmf_outPractical slatepencil-trs-dur_short",
        pending ? "slatepencil-op_60%" : "",
      )}
      columns={templates}
      selectable={selectable}
      onKeyDown={handleKeyDown}
      onBlur={(event) => {
        // The cursor stays while a menu or calendar opened from a cell has the keyboard.
        if (editing) return;
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setFocus(null);
      }}
    >
      <RecordTable.HeaderRow>
        {selection ? (
          <RecordTable.SelectCell
            label={selectLabel ?? "Select all"}
            checked={selection.allSelected}
            indeterminate={selection.someSelected && !selection.allSelected}
            onCheckedChange={selection.onToggleAll}
          />
        ) : null}
        {shown.map((column) => {
          const direction = sortDirection(order, column.sortKey);
          return (
            <GridHeaderCell
              key={column.id}
              column={column}
              sorted={column.sortKey && order !== defaultSort ? direction : undefined}
              canSort={canSort}
              canMoveLeft={grid.canMove(column.id, -1)}
              canMoveRight={grid.canMove(column.id, 1)}
              onSort={(next) => {
                if (column.sortKey) onSortChange?.(sortFor(column.sortKey, next, defaultSort));
              }}
              onMove={(by) => grid.move(column.id, by)}
              onHide={() => grid.hide(column.id)}
              onResize={isMobile ? undefined : (width) => grid.dragTo(column.id, width)}
              onResizeEnd={grid.settle}
              onResizeReset={() => grid.restoreWidth(column.id)}
            />
          );
        })}
        <AddColumnHeader
          hidden={grid.hidden as readonly GridColumn<Row>[]}
          canReset={!grid.isDefault}
          onShow={grid.show}
          onReset={grid.reset}
        />
      </RecordTable.HeaderRow>

      {rows.map((row, at) => {
        const picked = selection?.selected.has(row.id) ?? false;
        const name = rowName(row);
        const group = groupOf?.(row);
        const before = rows[at - 1];
        const startsGroup =
          group !== undefined && (before === undefined || groupOf?.(before).key !== group.key);
        const folded = group !== undefined && collapsed?.has(group.key) === true;
        return (
          <Fragment key={row.id}>
            {group && startsGroup ? (
              <RecordTable.GroupRow
                label={group.label}
                count={groupSizes.get(group.key) ?? 0}
                collapsed={folded}
                onCollapsedChange={(next) => onCollapsedChange?.(group.key, next)}
              />
            ) : null}
            {folded ? null : (
              <RecordTable.Row selected={picked} active={openId === row.id}>
                {selection ? (
                  <RecordTable.SelectCell
                    label={`Select ${name}`}
                    checked={picked}
                    onClickCapture={(event: MouseEvent) => {
                      shiftHeld.current = event.shiftKey;
                    }}
                    onCheckedChange={() => toggleRow(row.id)}
                  />
                ) : null}
                {shown.map((column) => {
                  const isFocused = focus?.rowId === row.id && focus.colId === column.id;
                  const isEditing = editing?.rowId === row.id && editing.colId === column.id;
                  const spec = column.editor;
                  return (
                    <GridCell
                      key={column.id}
                      rowId={row.id}
                      column={column}
                      tone={typeof column.tone === "function" ? column.tone(row) : column.tone}
                      focused={isFocused}
                      editing={isEditing}
                      onFocus={() => setFocus({ rowId: row.id, colId: column.id })}
                      onPointerDown={() => {
                        wasFocused.current = isFocused;
                      }}
                      onPress={() => pressCell(row, column)}
                      onDoubleClick={() => !column.primary && startEditing(row, column)}
                      chip={
                        column.primary && onOpen && !isMobile && (openable?.(row) ?? true) ? (
                          <RecordTable.OpenChip
                            label={`Open ${name}`}
                            tabIndex={-1}
                            onClick={(event) => {
                              event.stopPropagation();
                              open(row);
                            }}
                          />
                        ) : null
                      }
                      editor={
                        isEditing && spec
                          ? {
                              row,
                              editor: spec,
                              seed: editing?.seed ?? null,
                              onCommit: (value, then) => void commit(row, column, value, then),
                              onCancel: () => {
                                setEditing(null);
                                focusCell(row.id, column.id);
                              },
                            }
                          : null
                      }
                      content={column.render(row)}
                    />
                  );
                })}
                {filler}
              </RecordTable.Row>
            )}
          </Fragment>
        );
      })}

      <EndSentinel
        active={hasMore === true}
        version={visible.length}
        onReach={onEndReached ?? (() => {})}
      />
      {onAdd ? <RecordTable.AddRow onClick={onAdd}>Add New</RecordTable.AddRow> : null}

      {total !== undefined ? (
        <GridFooter columns={shown} rows={rows} total={total} noun={noun} selectable={selectable} />
      ) : null}
    </RecordTable.Root>
  );
}
