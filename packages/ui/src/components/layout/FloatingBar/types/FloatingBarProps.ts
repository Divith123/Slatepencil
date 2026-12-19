import { type ComponentPropsWithRef, type ReactNode } from "react";

export type FloatingBarProps = Omit<ComponentPropsWithRef<"div">, "children"> & {
  /** Shows the bar. It slides up from the bottom edge and back down when closed. */
  open: boolean;
  /** Names the bar for assistive technology, for example "Selected items". */
  "aria-label": string;
  children: ReactNode;
};
