"use client";

import { Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tooltipRecipe } from "../Tooltip.classes";
import { type TooltipArrowProps } from "../types/popup/TooltipArrowProps";

const styles = tooltipRecipe();

export const TooltipArrow = ({ className, ...props }: TooltipArrowProps) => (
  <TooltipPrimitive.Arrow {...props} className={mergeClassNames(styles.arrow, className)} />
);
