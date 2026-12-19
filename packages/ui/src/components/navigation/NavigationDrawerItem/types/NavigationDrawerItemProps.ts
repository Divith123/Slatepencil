import { type useRender } from "@base-ui/react/use-render";
import { type ReactNode } from "react";

import { type IconComponent } from "../../../../icons";
import { type ThemeColor } from "../../../../theme";

import { type NavigationDrawerItemState } from "./NavigationDrawerItemState";
import { type NavigationDrawerSubItemState } from "./NavigationDrawerSubItemState";

export type NavigationDrawerItemProps = Omit<
  useRender.ComponentProps<"a", NavigationDrawerItemState>,
  "children" | "color"
> & {
  /** Text of the item. In the collapsed drawer it becomes the tooltip and the accessible name. */
  label: string;
  /** Icon component rendered before the label. Shown alone in the collapsed drawer. */
  icon?: IconComponent;
  /** Tints the icon with the palette's shade of this colour, so items are told apart at a glance. */
  iconThemeColor?: ThemeColor | null;
  /** Marks the item for the current page and sets `aria-current="page"`. */
  active?: boolean;
  disabled?: boolean;
  /** `soon` disables the item and shows a "Soon" pill. `new` shows a "New" pill. */
  modifier?: "soon" | "new";
  /**
   * Controls at the end of the row, such as a "more" menu. They appear on hover and focus, and
   * are hidden while the drawer is collapsed.
   */
  rightOptions?: ReactNode;
  /** `always` keeps the right-hand controls showing; `hover` shows them under the pointer. */
  rightOptionsVisibility?: "hover" | "always";
  /** `tertiary` mutes the item for secondary destinations; `accent` colours it, for a call to act such as Upgrade. */
  variant?: "default" | "tertiary" | "accent";
  /**
   * Sets the item as a child of the item above it and draws its connector. Get the
   * value from `getNavigationDrawerSubItemState`.
   */
  subItem?: NavigationDrawerSubItemState;
};
