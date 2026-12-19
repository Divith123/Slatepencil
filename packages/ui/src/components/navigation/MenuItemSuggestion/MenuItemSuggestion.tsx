"use client";

import { clsx } from "clsx";
import { type MouseEvent } from "react";
import { type MenuItemSuggestionProps } from "./types/MenuItemSuggestionProps";

import { MenuItemLeftContent } from "../MenuItem/internal/MenuItemLeftContent";
import { StyledMenuItemLeftContent } from "../MenuItem/internal/StyledMenuItemBase";
import { handleClickableElementKeyDown } from "../../../utilities/events/handleClickableElementKeyDown";
import { isDefined } from "../../../utilities/guards/isDefined";

import { menuItemSuggestionRecipe } from "./MenuItemSuggestion.classes";

const styles = menuItemSuggestionRecipe();

export const MenuItemSuggestion = ({
  LeftIcon,
  iconContainer = "none",
  text,
  contextualText = undefined,
  contextualTextPosition = "left",
  className,
  selected,
  onClick,
}: MenuItemSuggestionProps) => {
  const handleMenuItemClick = (event: MouseEvent<HTMLLIElement>) => {
    if (!onClick) return;
    event.preventDefault();
    event.stopPropagation();

    onClick?.(event);
  };

  return (
    <li
      className={clsx(styles.suggestionMenuItem, className)}
      data-selected={selected || undefined}
      role={isDefined(onClick) ? "button" : undefined}
      tabIndex={isDefined(onClick) ? 0 : undefined}
      onClick={handleMenuItemClick}
      onKeyDown={handleClickableElementKeyDown}
    >
      <StyledMenuItemLeftContent>
        <MenuItemLeftContent
          LeftIcon={LeftIcon ?? undefined}
          text={text}
          contextualText={contextualText}
          contextualTextPosition={contextualTextPosition}
          iconContainer={iconContainer}
        />
      </StyledMenuItemLeftContent>
    </li>
  );
};
