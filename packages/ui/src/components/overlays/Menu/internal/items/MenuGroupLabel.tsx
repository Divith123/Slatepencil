"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { menuRecipe } from "../../Menu.classes";
import { type MenuGroupLabelProps } from "../../types/items/MenuGroupLabelProps";

const styles = menuRecipe();

export const MenuGroupLabel = ({ className, ...props }: MenuGroupLabelProps) => (
  <MenuPrimitive.GroupLabel {...props} className={mergeClassNames(styles.groupLabel, className)} />
);
