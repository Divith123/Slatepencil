import { type IconComponent } from "../../../../icons";

export type NavigationDrawerMode = {
  value: string;
  /** Name of the mode. Shown beside the icon while active, and as the tooltip and accessible name. */
  label: string;
  icon: IconComponent;
  disabled?: boolean;
  /** Tooltip explaining why a disabled mode is unavailable. */
  disabledReason?: string;
};
