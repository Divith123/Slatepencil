"use client";

import { clsx } from "clsx";

import { IconChevronLeft } from "../../../../../icons";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownActionItemProps } from "../../types/items/DropdownActionItemProps";
import { DropdownActionItem } from "../items/DropdownActionItem";
import { useDropdownContext } from "../context/useDropdownContext";

const styles = dropdownRecipe();

export const DropdownBack = ({
  children = "Back",
  className,
  onClick,
  ...props
}: Omit<DropdownActionItemProps, "page" | "closeOnClick" | "actions" | "actionsVisibility">) => {
  const { goBack, canGoBack } = useDropdownContext();

  return (
    <DropdownActionItem
      {...props}
      className={clsx(styles.back, className)}
      data-dropdown-back=""
      disabled={props.disabled || !canGoBack}
      startIcon={<IconChevronLeft className={styles.backIcon} />}
      closeOnClick={false}
      onClick={(event) => {
        onClick?.(event);

        if (event.defaultPrevented) {
          return;
        }

        goBack();
      }}
    >
      {children}
    </DropdownActionItem>
  );
};
