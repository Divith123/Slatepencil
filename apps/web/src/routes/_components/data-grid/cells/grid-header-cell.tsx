import {
  Dropdown,
  IconArrowDown,
  IconArrowUp,
  IconCheck,
  IconChevronLeft,
  IconChevronRight,
  IconEyeOff,
  IconPlus,
  IconRefresh,
  LightIconButton,
  RecordTable,
} from "@repo/ui";

import type { GridColumn } from "../grid-types";

/**
 * A column's heading. Pressing it opens what can be done to the column: order the table by it,
 * move it, hide it. Its far edge can be dragged to change the width.
 */
export function GridHeaderCell<Row>({
  column,
  sorted,
  canSort,
  canMoveLeft,
  canMoveRight,
  onSort,
  onMove,
  onHide,
  onResize,
  onResizeEnd,
  onResizeReset,
}: {
  column: GridColumn<Row>;
  sorted: "asc" | "desc" | undefined;
  canSort: boolean;
  canMoveLeft: boolean;
  canMoveRight: boolean;
  onSort: (direction: "asc" | "desc" | null) => void;
  onMove: (by: -1 | 1) => void;
  onHide: () => void;
  /** Leave out where columns cannot be dragged, such as a phone. */
  onResize?: (width: number) => void;
  onResizeEnd: () => void;
  onResizeReset: () => void;
}) {
  const sortable = canSort && column.sortKey !== undefined;
  const hideable = column.primary !== true && column.locked !== true;
  const heading = {
    pinned: column.primary === true,
    icon: column.icon,
    sorted,
    onResize,
    onResizeEnd,
    onResizeReset,
  };

  if (!sortable && !hideable) {
    return <RecordTable.HeaderCell {...heading}>{column.label}</RecordTable.HeaderCell>;
  }

  return (
    <Dropdown.Root type="menu">
      <Dropdown.Trigger
        nativeButton={false}
        render={
          <RecordTable.HeaderCell {...heading} interactive>
            {column.label}
          </RecordTable.HeaderCell>
        }
      />
      <Dropdown.Content align="start" width={200}>
        {sortable ? (
          <Dropdown.Section>
            <Dropdown.ActionItem
              endIcon={sorted === "asc" ? <IconCheck size={16} /> : undefined}
              startIcon={<IconArrowUp size={16} />}
              onClick={() => onSort("asc")}
            >
              Sort ascending
            </Dropdown.ActionItem>
            <Dropdown.ActionItem
              endIcon={sorted === "desc" ? <IconCheck size={16} /> : undefined}
              startIcon={<IconArrowDown size={16} />}
              onClick={() => onSort("desc")}
            >
              Sort descending
            </Dropdown.ActionItem>
            {sorted ? (
              <Dropdown.ActionItem onClick={() => onSort(null)}>Remove sort</Dropdown.ActionItem>
            ) : null}
          </Dropdown.Section>
        ) : null}
        {sortable && hideable ? <Dropdown.Separator /> : null}
        {hideable ? (
          <Dropdown.Section>
            {canMoveLeft ? (
              <Dropdown.ActionItem
                closeOnClick={false}
                startIcon={<IconChevronLeft size={16} />}
                onClick={() => onMove(-1)}
              >
                Move left
              </Dropdown.ActionItem>
            ) : null}
            {canMoveRight ? (
              <Dropdown.ActionItem
                closeOnClick={false}
                startIcon={<IconChevronRight size={16} />}
                onClick={() => onMove(1)}
              >
                Move right
              </Dropdown.ActionItem>
            ) : null}
            <Dropdown.ActionItem startIcon={<IconEyeOff size={16} />} onClick={onHide}>
              Hide
            </Dropdown.ActionItem>
          </Dropdown.Section>
        ) : null}
      </Dropdown.Content>
    </Dropdown.Root>
  );
}

/** The heading at the end of the row: a plus that opens the hidden columns, to show them again. */
export function AddColumnHeader<Row>({
  hidden,
  canReset,
  onShow,
  onReset,
}: {
  hidden: readonly GridColumn<Row>[];
  canReset: boolean;
  onShow: (id: string) => void;
  onReset: () => void;
}) {
  return (
    <RecordTable.HeaderCell aria-label="Columns">
      <Dropdown.Root type="menu">
        <Dropdown.Trigger
          render={
            <LightIconButton size="sm" aria-label="Show or hide columns">
              <IconPlus />
            </LightIconButton>
          }
        />
        <Dropdown.Content align="start" width={220}>
          <Dropdown.Header>
            <Dropdown.Title>Hidden columns</Dropdown.Title>
          </Dropdown.Header>
          <Dropdown.Section>
            {hidden.length === 0 ? (
              <Dropdown.Empty>Every column is showing</Dropdown.Empty>
            ) : (
              hidden.map((column) => (
                <Dropdown.ActionItem
                  key={column.id}
                  startIcon={column.icon}
                  onClick={() => onShow(column.id)}
                >
                  {column.label}
                </Dropdown.ActionItem>
              ))
            )}
          </Dropdown.Section>
          {canReset ? (
            <>
              <Dropdown.Separator />
              <Dropdown.Section>
                <Dropdown.ActionItem startIcon={<IconRefresh size={16} />} onClick={onReset}>
                  Reset columns
                </Dropdown.ActionItem>
              </Dropdown.Section>
            </>
          ) : null}
        </Dropdown.Content>
      </Dropdown.Root>
    </RecordTable.HeaderCell>
  );
}
