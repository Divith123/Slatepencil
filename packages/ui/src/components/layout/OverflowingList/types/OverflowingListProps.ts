import { type ComponentPropsWithRef, type ReactElement } from "react";

export type OverflowingListProps = Omit<ComponentPropsWithRef<"div">, "children"> & {
  children: ReactElement[];
  /** `always` shows the "+N" count, `never` hides it, `auto` shows it while the list is hovered or focused. */
  overflowCount?: "auto" | "always" | "never";
  maxInlineCount?: number;
  overflowLabel?: string;
};
