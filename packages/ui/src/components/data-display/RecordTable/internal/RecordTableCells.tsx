"use client";

import { clsx } from "clsx";
import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from "react";

import { IconArrowDown, IconArrowUp, IconExpand } from "../../../../icons";
import { Checkbox } from "../../../selection/Checkbox/Checkbox";

import {
  type RecordTableCellProps,
  type RecordTableFooterCellProps,
  type RecordTableHeaderCellProps,
  type RecordTableOpenChipProps,
  type RecordTableSelectCellProps,
} from "../types/RecordTableProps";

import { recordTableRecipe } from "../RecordTable.classes";

const styles = recordTableRecipe();

export const RecordTableCell = ({
  tone = "primary",
  pinned = false,
  focused = false,
  editing = false,
  className,
  ref,
  ...props
}: RecordTableCellProps) => (
  <div
    role="gridcell"
    {...props}
    ref={ref}
    data-tone={tone}
    data-pinned={pinned || undefined}
    data-focused={focused || undefined}
    data-editing={editing || undefined}
    className={clsx(styles.cell, className)}
  />
);

const RESIZE_STEP = 16;

export const RecordTableHeaderCell = ({
  icon,
  pinned = false,
  interactive = false,
  sorted,
  onResize,
  onResizeEnd,
  onResizeReset,
  minWidth = 56,
  className,
  children,
  ref,
  ...props
}: RecordTableHeaderCellProps) => {
  const cell = useRef<HTMLDivElement | null>(null);
  const drag = useRef<{ x: number; width: number } | null>(null);
  // A separator that can be focused and moved has to say where it stands (`aria-valuenow`): here,
  // the width of the column, kept current as it changes.
  const [columnWidth, setColumnWidth] = useState<number | undefined>();
  // Whether the column can be resized, not which callback does it: a new callback each render
  // must not tear the observer down and set it up again.
  const resizable = onResize !== undefined;
  useEffect(() => {
    const node = cell.current;
    if (!node || !resizable) return;
    const measure = () => setColumnWidth(Math.round(node.getBoundingClientRect().width));
    measure();
    const watcher = new ResizeObserver(measure);
    watcher.observe(node);
    return () => watcher.disconnect();
  }, [resizable]);

  const setRef = (node: HTMLDivElement | null) => {
    cell.current = node;
    if (typeof ref === "function") ref(node);
    else if (ref) ref.current = node;
  };

  const start = (event: PointerEvent<HTMLSpanElement>) => {
    if (!cell.current) return;
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { x: event.clientX, width: cell.current.getBoundingClientRect().width };
    cell.current.setAttribute("data-resizing", "");
  };
  const move = (event: PointerEvent<HTMLSpanElement>) => {
    if (!drag.current) return;
    const width = Math.max(
      minWidth,
      Math.round(drag.current.width + event.clientX - drag.current.x),
    );
    onResize?.(width);
  };
  const end = (event: PointerEvent<HTMLSpanElement>) => {
    if (!drag.current) return;
    drag.current = null;
    cell.current?.removeAttribute("data-resizing");
    event.currentTarget.releasePointerCapture(event.pointerId);
    onResizeEnd?.();
  };
  const key = (event: KeyboardEvent<HTMLSpanElement>) => {
    if (!cell.current || (event.key !== "ArrowLeft" && event.key !== "ArrowRight")) return;
    event.preventDefault();
    event.stopPropagation();
    const width = cell.current.getBoundingClientRect().width;
    const by = event.key === "ArrowRight" ? RESIZE_STEP : -RESIZE_STEP;
    onResize?.(Math.max(minWidth, Math.round(width + by)));
  };

  return (
    <div
      aria-sort={sorted === "asc" ? "ascending" : sorted === "desc" ? "descending" : undefined}
      {...props}
      // A heading that opens a menu stays a heading; the trigger must not turn it into a button.
      role="columnheader"
      ref={setRef}
      data-pinned={pinned || undefined}
      data-interactive={interactive || undefined}
      className={clsx(styles.headerCell, className)}
    >
      {icon ? (
        <span className={styles.headerIcon} aria-hidden>
          {icon}
        </span>
      ) : null}
      <span className={styles.headerLabel}>{children}</span>
      {sorted ? (
        <span className={styles.headerSort} aria-hidden>
          {sorted === "asc" ? <IconArrowUp /> : <IconArrowDown />}
        </span>
      ) : null}
      {onResize ? (
        <span
          role="separator"
          aria-orientation="vertical"
          aria-label="Resize column"
          aria-valuenow={columnWidth}
          aria-valuemin={minWidth}
          tabIndex={0}
          className={styles.resizeHandle}
          onPointerDown={start}
          onPointerMove={move}
          onPointerUp={end}
          onPointerCancel={end}
          onKeyDown={key}
          onKeyUp={(event) => {
            if (event.key === "ArrowLeft" || event.key === "ArrowRight") onResizeEnd?.();
          }}
          onDoubleClick={onResizeReset}
          onClick={(event) => event.stopPropagation()}
        />
      ) : null}
    </div>
  );
};

/** A cell of the totals row under the table. */
export const RecordTableFooterCell = ({
  pinned = false,
  className,
  ref,
  ...props
}: RecordTableFooterCellProps) => (
  <div
    role="gridcell"
    {...props}
    ref={ref}
    data-pinned={pinned || undefined}
    className={clsx(styles.footerCell, className)}
  />
);

/** The small "Open" button at the end of a row's name: it shows when the row is hovered or the name is focused. */
export const RecordTableOpenChip = ({
  label,
  className,
  children = "Open",
  ref,
  ...props
}: RecordTableOpenChipProps) => (
  <button
    type="button"
    aria-label={label}
    {...props}
    ref={ref}
    className={clsx(styles.openChip, className)}
  >
    <IconExpand />
    <span>{children}</span>
  </button>
);

/** The narrow column that holds a row's checkbox, or the header's select-all checkbox. */
export const RecordTableSelectCell = ({
  checked,
  indeterminate = false,
  onCheckedChange,
  label,
  className,
  ref,
  ...props
}: RecordTableSelectCellProps) => (
  <div
    role="gridcell"
    {...props}
    ref={ref}
    data-record-select=""
    className={clsx(styles.selectCell, className)}
  >
    <Checkbox
      aria-label={label}
      checked={checked}
      indeterminate={indeterminate}
      onCheckedChange={onCheckedChange}
    />
  </div>
);
