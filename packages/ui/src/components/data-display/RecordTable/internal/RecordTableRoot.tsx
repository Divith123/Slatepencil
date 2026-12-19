"use client";

import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { type RecordTableRootProps } from "../types/RecordTableProps";

import { recordTableRecipe } from "../RecordTable.classes";

const styles = recordTableRecipe();

export const RecordTableRoot = ({
  columns,
  selectable = true,
  className,
  style,
  children,
  ref,
  ...props
}: RecordTableRootProps) => (
  <div
    role="grid"
    data-tour="records"
    // A grid with nothing in it to focus must take focus itself, or the keyboard cannot scroll it.
    tabIndex={selectable ? undefined : 0}
    {...props}
    ref={ref}
    data-selectable={selectable}
    className={clsx(styles.root, className)}
    style={{ ...style, "--tw-record-columns": columns } as CSSProperties}
  >
    {children}
  </div>
);
