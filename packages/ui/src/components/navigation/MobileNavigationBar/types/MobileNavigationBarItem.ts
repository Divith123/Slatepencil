import { type IconComponent } from "../../../../icons";

export type MobileNavigationBarItem = {
  /** Identifies the item for `activeItem`. */
  name: string;
  /** Accessible name; the bar shows icons only. */
  label: string;
  icon: IconComponent;
  onClick: () => void;
};
