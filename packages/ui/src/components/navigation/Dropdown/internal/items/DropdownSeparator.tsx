"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithRef } from "react";

import { MenuSeparator } from "../../../../overlays/Menu/internal/items/MenuSeparator";

import { dropdownRecipe } from "../../Dropdown.classes";

const styles = dropdownRecipe();

export const DropdownSeparator = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <MenuSeparator
    {...props}
    role="separator"
    data-dropdown-separator=""
    className={clsx(styles.separator, className)}
  />
);
