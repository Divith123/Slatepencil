"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { type ComponentPropsWithRef, type MouseEvent } from "react";

import { isDefined } from "../../../../utilities/guards/isDefined";

import { type RecordTableRowProps } from "../types/RecordTableProps";

import { recordTableRecipe } from "../RecordTable.classes";

const styles = recordTableRecipe();

export const RecordTableRow = ({
  selected = false,
  active = false,
  className,
  onClick,
  render,
  ref,
  ...props
}: RecordTableRowProps) =>
  useRender({
    render,
    ref,
    props: {
      role: "row",
      ...props,
      // Ticking a row's checkbox is not opening the row.
      onClick: onClick
        ? (event: MouseEvent<HTMLDivElement>) => {
            if (!(event.target as HTMLElement).closest("[data-record-select]")) onClick(event);
          }
        : undefined,
      "aria-selected": selected || undefined,
      "data-selected": selected || undefined,
      "data-active": active || undefined,
      "data-clickable": isDefined(onClick) || isDefined(render) || undefined,
      className: clsx(styles.row, className),
    },
  });

export const RecordTableHeaderRow = ({
  className,
  ref,
  ...props
}: ComponentPropsWithRef<"div">) => (
  <div role="row" {...props} ref={ref} className={clsx(styles.headerRow, className)} />
);

/** The totals row, stuck to the bottom edge of the table's scrolling area. */
export const RecordTableFooterRow = ({
  className,
  ref,
  ...props
}: ComponentPropsWithRef<"div">) => (
  <div role="row" {...props} ref={ref} className={clsx(styles.footerRow, className)} />
);
