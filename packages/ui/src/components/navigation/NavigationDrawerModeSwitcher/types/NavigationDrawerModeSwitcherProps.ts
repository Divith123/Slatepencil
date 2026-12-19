import { type ComponentProps } from "react";

import { type NavigationDrawerMode } from "./NavigationDrawerMode";

export type NavigationDrawerModeSwitcherProps = Omit<
  ComponentProps<"div">,
  "children" | "onChange"
> & {
  modes: NavigationDrawerMode[];
  /** `value` of the active mode. */
  value: string;
  onValueChange: (value: string) => void;
};
