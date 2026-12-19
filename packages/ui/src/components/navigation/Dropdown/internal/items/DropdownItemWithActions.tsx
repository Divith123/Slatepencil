"use client";

import { clsx } from "clsx";
import { type ReactNode } from "react";

import { IconCheck, IconChevronRight } from "../../../../../icons";
import { listItemRecipe } from "../../../ListItem/ListItem.classes";
import { type ListItemProps } from "../../../ListItem/types/ListItemProps";

import { dropdownRecipe } from "../../Dropdown.classes";

const listItemStyles = listItemRecipe();

const styles = dropdownRecipe();

const DROPDOWN_ITEM_SELECTOR = "[data-dropdown-item]";

type DropdownItemWithActionsProps = Pick<
  ListItemProps,
  | "actions"
  | "actionsVisibility"
  | "color"
  | "selected"
  | "focused"
  | "indicator"
  | "disabled"
  | "hasSubmenu"
> & {
  children: ReactNode;
};

export const DropdownItemWithActions = ({
  actions,
  actionsVisibility = "hover",
  color = "neutral",
  selected = false,
  focused = false,
  indicator = "none",
  disabled = false,
  hasSubmenu = false,
  children,
}: DropdownItemWithActionsProps) => (
  <div
    className={clsx(listItemStyles.root, styles.itemWithActions)}
    role="none"
    data-actions-visibility={actionsVisibility}
    data-color={color}
    data-selected={selected ? "" : undefined}
    data-highlighted={focused ? "" : undefined}
    data-indicator={indicator}
    data-disabled={disabled ? "" : undefined}
    onClick={(event) => {
      if (event.target !== event.currentTarget) {
        return;
      }

      event.currentTarget.querySelector<HTMLElement>(DROPDOWN_ITEM_SELECTOR)?.click();
    }}
  >
    {children}
    <span className={clsx(listItemStyles.actions, styles.itemActions)}>{actions}</span>
    {indicator === "check" && selected && (
      <IconCheck
        className={clsx(listItemStyles.checkIndicator, styles.itemDecoration)}
        aria-hidden
      />
    )}
    {hasSubmenu && (
      <IconChevronRight
        className={clsx(listItemStyles.submenuIcon, styles.itemDecoration)}
        aria-hidden
      />
    )}
  </div>
);
