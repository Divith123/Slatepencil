"use client";

import { type DropdownSubmenuProps } from "../../types/items/DropdownSubmenuProps";
import { DropdownRoot } from "../structure/DropdownRoot";

export const DropdownSubmenu = ({ type = "menu", ...props }: DropdownSubmenuProps) => (
  <DropdownRoot {...props} type={type} isSubmenu />
);
