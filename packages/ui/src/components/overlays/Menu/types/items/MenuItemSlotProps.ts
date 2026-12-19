import { type ListItemProps } from "../../../../navigation/ListItem/types/ListItemProps";

export type MenuItemSlotProps = Pick<
  ListItemProps,
  | "color"
  | "startIcon"
  | "endIcon"
  | "description"
  | "descriptionPlacement"
  | "shortcut"
  | "shortcutJoinLabel"
>;
