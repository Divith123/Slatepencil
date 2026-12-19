"use client";

import { isDefined } from "../../../utilities/guards/isDefined";
import { IconChevronRight } from "../../../icons";
import { type MouseEvent } from "react";
import { type MenuItemProps } from "./types/MenuItemProps";

import { MenuItemLeftContent } from "./internal/MenuItemLeftContent";
import {
  StyledHoverableMenuItemBase,
  StyledMenuItemRightContent,
} from "./internal/StyledMenuItemBase";
import { Shortcut } from "../../typography/Shortcut/Shortcut";
import { useTheme } from "../../../theme";
import { clsx } from "clsx";

import { menuItemRecipe } from "./MenuItem.classes";

const styles = menuItemRecipe();

export const MenuItem = ({
  accent = "default",
  className,
  iconContainer = "none",
  iconButtons,
  iconButtonsVisibility = "hover",
  LeftIcon,
  iconThemeColor,
  LeftComponent,
  RightIcon,
  RightComponent,
  onClick,
  onMouseEnter,
  onMouseLeave,
  testId,
  text,
  contextualTextPosition = "left",
  contextualText,
  hasSubMenu = false,
  disabled = false,
  focused = false,
  selected = false,
  shortcut,
  shortcutJoinLabel,
  isSubMenuOpened = false,
}: MenuItemProps) => {
  const theme = useTheme();
  const handleMenuItemClick = (event: MouseEvent<HTMLDivElement>) => {
    if (!onClick) return;
    event.preventDefault();
    event.stopPropagation();

    onClick?.(event);
  };

  return (
    <StyledHoverableMenuItemBase
      data-testid={testId ?? undefined}
      onClick={disabled ? undefined : handleMenuItemClick}
      disabled={disabled}
      className={className}
      accent={accent}
      buttonsVisibility={iconButtonsVisibility}
      onMouseEnter={onMouseEnter}
      onMouseLeave={onMouseLeave}
      focused={focused || selected}
    >
      <MenuItemLeftContent
        LeftIcon={LeftIcon ?? undefined}
        iconThemeColor={iconThemeColor}
        LeftComponent={LeftComponent}
        iconContainer={iconContainer}
        text={text}
        contextualText={contextualText}
        contextualTextPosition={contextualTextPosition}
        disabled={disabled}
      />

      <StyledMenuItemRightContent>
        {iconButtons && (
          <StyledMenuItemRightContent className="hoverable-buttons">
            {iconButtons}
          </StyledMenuItemRightContent>
        )}
        {isDefined(shortcut) && (
          <Shortcut shortcut={shortcut} sequenceJoinLabel={shortcutJoinLabel} />
        )}
        {RightIcon && <RightIcon size={theme.icon.size.md} />}
        {RightComponent}
        {hasSubMenu && (
          <div
            className={clsx(styles.subMenuIcon, isSubMenuOpened && styles.subMenuIconOpened)}
            style={{ visibility: disabled ? "hidden" : "visible" }}
          >
            <IconChevronRight size={theme.icon.size.sm} color={theme.font.color.light} />
          </div>
        )}
      </StyledMenuItemRightContent>
    </StyledHoverableMenuItemBase>
  );
};
