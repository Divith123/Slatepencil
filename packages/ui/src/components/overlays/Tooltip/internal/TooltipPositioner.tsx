"use client";

import { Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip";

import { useProvidedTextDirection } from "../../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tooltipRecipe } from "../Tooltip.classes";
import { type TooltipPositionerProps } from "../types/positioning/TooltipPositionerProps";

const styles = tooltipRecipe();

export const TooltipPositioner = ({ className, ...props }: TooltipPositionerProps) => {
  const direction = useProvidedTextDirection();

  return (
    <TooltipPrimitive.Positioner
      dir={direction}
      {...props}
      className={mergeClassNames(styles.positioner, className)}
    />
  );
};
