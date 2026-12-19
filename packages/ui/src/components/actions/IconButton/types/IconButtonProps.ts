import { type ReactNode } from "react";

import { type IconButtonSize } from "./IconButtonSize";

import { type ButtonProps } from "../../Button/types/ButtonProps";
import { type TooltipSide } from "../../../overlays/Tooltip/types/positioning/TooltipSide";

export type IconButtonProps = Omit<
  ButtonProps,
  | "size"
  | "aria-label"
  | "children"
  | "startIcon"
  | "endIcon"
  | "shortcut"
  | "shortcutJoinLabel"
  | "width"
  | "loadingPosition"
> & {
  size?: IconButtonSize;
  shape?: "square" | "round";
  children: ReactNode;
  "aria-label": string;
  tooltip?: string;
  tooltipPlace?: TooltipSide;
  tooltipDelay?: number;
  tooltipOffset?: number;
};
