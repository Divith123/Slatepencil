"use client";

import { clsx } from "clsx";

import { IconChevronDown } from "../../../../icons";

import { type RecordTableGroupRowProps } from "../types/RecordTableProps";

import { recordTableRecipe } from "../RecordTable.classes";

const styles = recordTableRecipe();

export const RecordTableGroupRow = ({
  label,
  count,
  collapsed = false,
  onCollapsedChange,
  className,
  ref,
  ...props
}: RecordTableGroupRowProps) => {
  const toggle = () => onCollapsedChange?.(!collapsed);
  return (
    // The row takes the mouse and the keys; the cell inside is what gets focus and says whether the
    // group is open, since a grid's rows cannot be expanded, only its cells can.
    <div
      role="row"
      {...props}
      ref={ref}
      data-collapsed={collapsed || undefined}
      className={clsx(styles.groupRow, className)}
      onClick={toggle}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          toggle();
        }
      }}
    >
      <div role="gridcell" tabIndex={0} aria-expanded={!collapsed} className={styles.groupLabel}>
        <span className={styles.groupChevron} aria-hidden>
          <IconChevronDown size="var(--t-icon-size-sm)" />
        </span>
        {label}
        <span className={styles.groupCount}>{count}</span>
      </div>
    </div>
  );
};
