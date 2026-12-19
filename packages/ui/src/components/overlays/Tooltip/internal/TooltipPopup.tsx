"use client";

import { Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tooltipRecipe } from "../Tooltip.classes";
import { type TooltipPopupProps } from "../types/popup/TooltipPopupProps";

const styles = tooltipRecipe();

export const TooltipPopup = ({ className, exit = "instant", ...props }: TooltipPopupProps) => (
  <TooltipPrimitive.Popup
    role="tooltip"
    data-with-exit-animation={exit === "animated" || undefined}
    {...props}
    className={mergeClassNames(styles.popup, className)}
  />
);
