"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { isDefined } from "../../../../utilities/guards/isDefined";

import { type TableRowProps } from "../types/TableRowProps";

import { tableRecipe } from "../Table.classes";

const styles = tableRecipe();

export const TableRow = ({
  columns,
  mobileColumns,
  selected = false,
  expanded = false,
  clickable,
  className,
  style,
  onClick,
  render,
  ref,
  ...props
}: TableRowProps) => {
  const isClickable = clickable ?? (isDefined(onClick) || isDefined(render));

  return useRender({
    render,
    ref,
    props: {
      ...props,
      onClick,
      "data-table-row": "",
      "data-selected": selected || undefined,
      "data-expanded": expanded || undefined,
      "data-clickable": isClickable || undefined,
      className: clsx(styles.row, className),
      style: {
        ...style,
        ...(isDefined(columns) ? { "--tw-table-columns": columns } : null),
        ...(isDefined(mobileColumns) ? { "--tw-table-columns-mobile": mobileColumns } : null),
      } as CSSProperties,
    },
  });
};
