import { type Tooltip as TooltipPrimitive } from "@base-ui/react/tooltip";

export type TooltipPopupProps = TooltipPrimitive.Popup.Props & {
  /** `animated` fades and slides the tooltip out; `instant` removes it at once. */
  exit?: "instant" | "animated";
};
