"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { menuRecipe } from "../../Menu.classes";
import { type MenuRadioGroupProps } from "../../types/items/MenuRadioGroupProps";

const styles = menuRecipe();

export const MenuRadioGroup = ({ className, ...props }: MenuRadioGroupProps) => (
  <MenuPrimitive.RadioGroup {...props} className={mergeClassNames(styles.group, className)} />
);
