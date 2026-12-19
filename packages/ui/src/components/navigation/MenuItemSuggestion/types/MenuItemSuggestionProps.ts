import { type IconComponent } from "../../../../icons";
import { type MenuItemIconContainer } from "../../MenuItem/types/MenuItemIconContainer";
import { type MouseEvent } from "react";

export type MenuItemSuggestionProps = {
  LeftIcon?: IconComponent | null;
  iconContainer?: MenuItemIconContainer;
  text: string;
  contextualText?: string;
  contextualTextPosition?: "left" | "right";
  selected?: boolean;
  className?: string;
  onClick?: (event: MouseEvent<HTMLLIElement>) => void;
};
