"use client";

import { Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip";

import { useThemeContainer } from "../../../../theme";

import { type TooltipPortalProps } from "../types/positioning/TooltipPortalProps";

export const TooltipPortal = ({ container, ...props }: TooltipPortalProps) => {
  const themeContainer = useThemeContainer();

  return (
    <TooltipPrimitive.Portal {...props} container={container ?? themeContainer ?? undefined} />
  );
};
