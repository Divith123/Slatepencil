"use client";

import { Select as SelectPrimitive } from "@base-ui/react/select";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { selectRecipe } from "../Select.classes";
import { type SelectGroupLabelProps } from "../types/SelectGroupLabelProps";

const styles = selectRecipe();

export const SelectGroupLabel = ({ className, ...props }: SelectGroupLabelProps) => (
  <SelectPrimitive.GroupLabel
    {...props}
    className={mergeClassNames(styles.groupLabel, className)}
  />
);
