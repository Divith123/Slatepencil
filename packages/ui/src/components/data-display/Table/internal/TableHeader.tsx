"use client";

import { clsx } from "clsx";

import { type TableHeaderProps } from "../types/TableHeaderProps";

import { tableRecipe } from "../Table.classes";

const styles = tableRecipe();

export const TableHeader = ({ align = "left", className, ref, ...props }: TableHeaderProps) => (
  <div
    {...props}
    ref={ref}
    data-table-header=""
    data-align={align}
    className={clsx(styles.header, className)}
  />
);
