import { type ComponentProps, type ReactNode } from "react";

import { type IconComponent } from "../../../../icons";

export type PageHeaderProps = Omit<ComponentProps<"header">, "title"> & {
  /** Page title. Plain strings truncate with a tooltip. */
  title?: ReactNode;
  /** Icon shown before the title. */
  icon?: IconComponent;
  /** Controls before the icon, such as the expand button of a collapsed navigation drawer. */
  start?: ReactNode;
  /** A control centred in the bar, such as the search. Hidden on a phone, which has its own. */
  center?: ReactNode;
  /** Actions at the end of the bar. */
  children?: ReactNode;
};
