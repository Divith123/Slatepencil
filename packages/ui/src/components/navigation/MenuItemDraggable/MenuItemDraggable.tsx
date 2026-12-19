"use client";

import { MenuItemLeftContent } from "../MenuItem/internal/MenuItemLeftContent";
import {
  StyledHoverableMenuItemBase,
  StyledMenuItemRightContent,
} from "../MenuItem/internal/StyledMenuItemBase";
import { type MenuItemDraggableProps } from "./types/MenuItemDraggableProps";

export const MenuItemDraggable = ({
  LeftIcon,
  iconContainer = "none",
  accent = "default",
  iconButtons,
  onClick,
  text,
  contextualText,
  isDragDisabled = false,
  className,
  iconButtonsVisibility = "hover",
  gripMode = "never",
}: MenuItemDraggableProps) => {
  const cursorType = gripMode !== "never" ? (isDragDisabled ? "default" : "drag") : "default";

  return (
    <StyledHoverableMenuItemBase
      onClick={onClick}
      accent={accent}
      className={className}
      buttonsVisibility={iconButtonsVisibility}
      cursor={cursorType}
    >
      <MenuItemLeftContent
        LeftIcon={LeftIcon}
        text={text}
        contextualText={contextualText}
        iconContainer={iconContainer}
        disabled={isDragDisabled}
        gripMode={gripMode}
      />
      {iconButtons && (
        <StyledMenuItemRightContent className="hoverable-buttons">
          {iconButtons}
        </StyledMenuItemRightContent>
      )}
    </StyledHoverableMenuItemBase>
  );
};
