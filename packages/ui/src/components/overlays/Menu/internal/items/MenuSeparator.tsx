"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { menuRecipe } from "../../Menu.classes";
import { type MenuSeparatorProps } from "../../types/items/MenuSeparatorProps";

const styles = menuRecipe();

export const MenuSeparator = ({ className, ...props }: MenuSeparatorProps) => (
  <MenuPrimitive.Separator {...props} className={mergeClassNames(styles.separator, className)} />
);
