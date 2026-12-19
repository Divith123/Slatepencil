import { type ComponentProps, type ReactNode } from "react";

export type NavigationDrawerHeaderProps = Omit<ComponentProps<"div">, "title" | "children"> & {
  /** Leading visual, such as the workspace avatar. Stays visible when the drawer is collapsed. */
  icon?: ReactNode;
  /** Text next to the icon. Hidden when the drawer is collapsed. */
  title?: ReactNode;
  /**
   * Items of a menu that opens from the icon and title, such as workspace and account
   * actions. Pass `Dropdown` items. A chevron marks the title as a menu.
   */
  menu?: ReactNode;
  /** Width of the menu in pixels. 200 when left out; widen it when the items carry a name and a line under it. */
  menuWidth?: number;
  /** Buttons at the end of the row. Hidden when the drawer is collapsed. */
  actions?: ReactNode;
  /** Buttons stacked under the row while the drawer is collapsed, such as search. */
  collapsedActions?: ReactNode;
  /** `none` drops the rule under the row and its fixed height, for use outside a `NavigationDrawer`. */
  border?: "line" | "none";
};
