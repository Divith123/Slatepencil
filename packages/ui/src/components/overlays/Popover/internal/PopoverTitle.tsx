"use client";

import { Popover as PopoverPrimitive } from "@base-ui/react/popover";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { popoverRecipe } from "../Popover.classes";
import { type PopoverTitleProps } from "../types/PopoverTitleProps";

const styles = popoverRecipe();

export const PopoverTitle = ({ className, ...props }: PopoverTitleProps) => (
  <PopoverPrimitive.Title {...props} className={mergeClassNames(styles.title, className)} />
);
