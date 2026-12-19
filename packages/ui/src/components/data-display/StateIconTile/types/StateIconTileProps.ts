import { type useRender } from "@base-ui/react/use-render";
import { type ReactNode } from "react";

export type StateIconTileProps = Omit<useRender.ComponentProps<"div">, "children" | "color"> & {
  icon: ReactNode;
  /** `accent` for something granted or on, `warning` for something revoked or off. */
  tone?: "accent" | "warning";
};
