"use client";

import { Select as SelectPrimitive } from "@base-ui/react/select";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { selectRecipe } from "../Select.classes";
import { type SelectValueProps } from "../types/SelectValueProps";

const styles = selectRecipe();

export const SelectValue = ({ className, ...props }: SelectValueProps) => (
  <SelectPrimitive.Value {...props} className={mergeClassNames(styles.value, className)} />
);
