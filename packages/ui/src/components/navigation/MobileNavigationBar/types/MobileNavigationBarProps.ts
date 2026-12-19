import { type ComponentProps } from "react";

import { type MobileNavigationBarItem } from "./MobileNavigationBarItem";

export type MobileNavigationBarProps = Omit<ComponentProps<"nav">, "children"> & {
  items: MobileNavigationBarItem[];
  /** `name` of the item for the current page. */
  activeItem?: string;
  /** Hides the bar, for example while a panel is open. */
  hidden?: boolean;
  /**
   * The bar hides while the page scrolls down and returns on scrolling up. Change this value
   * (for example the pathname) to show it again after navigating.
   */
  resetKey?: string;
};
