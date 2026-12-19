import { type useRender } from "@base-ui/react/use-render";
import { type ReactNode } from "react";

import { type TooltipSide } from "../../../overlays/Tooltip/types/positioning/TooltipSide";

import { type ChipSize } from "./ChipSize";
import { type ChipVariant } from "./ChipVariant";

export type ChipProps = Omit<useRender.ComponentProps<"div">, "color"> & {
  size?: ChipSize;
  variant?: ChipVariant;
  color?: "primary" | "secondary";
  shape?: "square" | "round";
  weight?: "regular" | "medium";
  disabled?: boolean;
  clickable?: boolean;
  nativeButton?: boolean;
  startElement?: ReactNode;
  endElement?: ReactNode;
  /** `line` draws a divider between the label and the end element. */
  endDivider?: "none" | "line";
  maxWidth?: number;
  tooltipLabel?: string;
  tooltipPlace?: TooltipSide;
  /** `overflow` shows the tooltip only when the label is cut short; `always` shows it every time. */
  tooltip?: "overflow" | "always";
  /** `hidden` leaves the label out, for a chip that is only its elements. */
  label?: "shown" | "hidden";
  /** `nothing` shows no placeholder when the chip has no text; `label` shows `emptyLabel`. */
  empty?: "label" | "nothing";
  emptyLabel?: string;
};
