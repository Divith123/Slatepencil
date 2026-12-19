"use client";

import { clsx } from "clsx";

import { IconPlus } from "../../../../icons";

import { type RecordTableAddRowProps } from "../types/RecordTableProps";

import { recordTableRecipe } from "../RecordTable.classes";

const styles = recordTableRecipe();

export const RecordTableAddRow = ({
  className,
  children,
  ref,
  ...props
}: RecordTableAddRowProps) => (
  // A grid holds rows, and a row holds cells; the wrappers say so without changing the layout.
  <div role="row" className={styles.addRowWrap}>
    <div role="gridcell" className={styles.addRowWrap}>
      <button type="button" {...props} ref={ref} className={clsx(styles.addRow, className)}>
        <span className={styles.addRowIcon} aria-hidden>
          <IconPlus />
        </span>
        <span className={styles.addRowLabel}>{children}</span>
      </button>
    </div>
  </div>
);
