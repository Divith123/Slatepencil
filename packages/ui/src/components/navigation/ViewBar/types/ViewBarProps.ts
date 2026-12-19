import { type ComponentPropsWithRef, type ReactNode } from "react";

export type ViewBarProps = Omit<ComponentPropsWithRef<"div">, "children"> & {
  /** The current view: its name and how many records it holds. */
  start: ReactNode;
  /** The buttons that shape the view: filter, sort, options. */
  end?: ReactNode;
  /** A row under the bar, such as the chips of the filters that apply. */
  details?: ReactNode;
  "aria-label": string;
};
