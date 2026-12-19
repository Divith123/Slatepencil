"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { menuRecipe } from "../../Menu.classes";
import { type MenuGroupProps } from "../../types/items/MenuGroupProps";

const styles = menuRecipe();

export const MenuGroup = ({ className, ...props }: MenuGroupProps) => (
  <MenuPrimitive.Group {...props} className={mergeClassNames(styles.group, className)} />
);
