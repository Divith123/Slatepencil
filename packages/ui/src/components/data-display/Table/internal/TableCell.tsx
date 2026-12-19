"use client";

import { clsx } from "clsx";

import { type TableCellProps } from "../types/TableCellProps";

import { tableRecipe } from "../Table.classes";

const styles = tableRecipe();

export const TableCell = ({
  align = "left",
  tone = "secondary",
  overflow = "wrap",
  className,
  ref,
  ...props
}: TableCellProps) => (
  <div
    {...props}
    ref={ref}
    data-align={align}
    data-tone={tone}
    data-truncate={overflow === "truncate" || undefined}
    className={clsx(styles.cell, className)}
  />
);
