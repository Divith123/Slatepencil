import { type MenuItemAccent } from "../../MenuItem/types/MenuItemAccent";
import { type MenuItemButtonsVisibility } from "../../MenuItem/types/MenuItemButtonsVisibility";
import { type AvatarProps } from "../../../data-display/Avatar/types/AvatarProps";
import { type MouseEvent, type ReactNode } from "react";

export type MenuItemAvatarProps = {
  accent?: MenuItemAccent;
  className?: string;
  iconButtons?: ReactNode;
  iconButtonsVisibility?: MenuItemButtonsVisibility;
  avatar?: Pick<AvatarProps, "src" | "colorSeed" | "name" | "size" | "shape"> | null;
  onClick?: (event: MouseEvent<HTMLDivElement>) => void;
  onMouseEnter?: (event: MouseEvent<HTMLDivElement>) => void;
  onMouseLeave?: (event: MouseEvent<HTMLDivElement>) => void;
  testId?: string;
  text: string;
  hasSubMenu?: boolean;
  contextualText?: ReactNode;
};
