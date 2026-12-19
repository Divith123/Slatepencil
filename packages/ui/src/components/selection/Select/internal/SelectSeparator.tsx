"use client";

import { Select as SelectPrimitive } from "@base-ui/react/select";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { selectRecipe } from "../Select.classes";
import { type SelectSeparatorProps } from "../types/SelectSeparatorProps";

const styles = selectRecipe();

export const SelectSeparator = ({ className, ...props }: SelectSeparatorProps) => (
  <SelectPrimitive.Separator {...props} className={mergeClassNames(styles.separator, className)} />
);
