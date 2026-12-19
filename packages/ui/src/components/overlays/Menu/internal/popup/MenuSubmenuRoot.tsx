"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { type MenuSubmenuRootProps } from "../../types/root/MenuSubmenuRootProps";
import { MenuNestingContext } from "./MenuNestingContext";

export const MenuSubmenuRoot = ({ children, ...props }: MenuSubmenuRootProps) => (
  <MenuNestingContext value={true}>
    <MenuPrimitive.SubmenuRoot {...props}>{children}</MenuPrimitive.SubmenuRoot>
  </MenuNestingContext>
);
