import { type useRender } from "@base-ui/react/use-render";
import { type ReactNode } from "react";

import { type IconComponent } from "../../../../icons";

export type AppRailItemState = {
  active: boolean;
  disabled: boolean;
};

export type AppRailItemProps = Omit<
  useRender.ComponentProps<"button", AppRailItemState>,
  "children" | "color"
> & {
  /** Short name under the icon, set in capitals. Also the tooltip and the accessible name. */
  label: string;
  /** Icon shown above the label. */
  icon?: IconComponent;
  /** Replaces the icon with your own visual, such as an `Avatar`. */
  leading?: ReactNode;
  /** Puts a dot on the icon, for something waiting such as unread notices. Say what in words, like "3 unread": it joins the accessible name. */
  badge?: string;
  /** Marks the current area and sets `aria-current="true"`. */
  active?: boolean;
  disabled?: boolean;
};
