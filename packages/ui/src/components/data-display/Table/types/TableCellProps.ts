import { type ComponentPropsWithRef } from "react";

export type TableCellProps = ComponentPropsWithRef<"div"> & {
  align?: "left" | "center" | "right";
  /** Text colour. Cells read as secondary text; use `primary` for the cell that names the row. */
  tone?: "primary" | "secondary" | "tertiary";
  /** `truncate` keeps the text on one line and ends it with an ellipsis. */
  overflow?: "wrap" | "truncate";
};
