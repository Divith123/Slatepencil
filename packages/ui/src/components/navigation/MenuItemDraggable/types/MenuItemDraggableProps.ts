import { type MenuItemAccent } from "../../MenuItem/types/MenuItemAccent";
import { type MenuItemButtonsVisibility } from "../../MenuItem/types/MenuItemButtonsVisibility";
import { type MenuItemIconContainer } from "../../MenuItem/types/MenuItemIconContainer";
import { type MenuItemDraggableGripMode } from "../../MenuItem/types/MenuItemDraggableGripMode";
import { type IconComponent } from "../../../../icons";
import { type ReactNode } from "react";

export type MenuItemDraggableProps = {
  LeftIcon?: IconComponent | undefined;
  iconContainer?: MenuItemIconContainer;
  accent?: MenuItemAccent;
  iconButtons?: ReactNode;
  onClick?: () => void;
  text: ReactNode;
  contextualText?: ReactNode;
  className?: string;
  iconButtonsVisibility?: MenuItemButtonsVisibility;
  gripMode?: MenuItemDraggableGripMode;
  isDragDisabled?: boolean;
};
