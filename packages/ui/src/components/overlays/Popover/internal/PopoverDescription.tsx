"use client";

import { Popover as PopoverPrimitive } from "@base-ui/react/popover";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { popoverRecipe } from "../Popover.classes";
import { type PopoverDescriptionProps } from "../types/PopoverDescriptionProps";

const styles = popoverRecipe();

export const PopoverDescription = ({ className, ...props }: PopoverDescriptionProps) => (
  <PopoverPrimitive.Description
    {...props}
    className={mergeClassNames(styles.description, className)}
  />
);
