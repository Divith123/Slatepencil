import { type useRender } from "@base-ui/react/use-render";
import { type ReactNode } from "react";

import { type TagColor } from "./TagColor";

export type TagProps = Omit<useRender.ComponentProps<"span">, "color"> & {
  color: TagColor;
  weight?: "regular" | "medium";
  disabled?: boolean;
  nativeButton?: boolean;
  variant?: "solid" | "soft" | "outline" | "ghost";
  startIcon?: ReactNode;
  /** `keep` never narrows the tag to fit, so its text is always whole. */
  overflow?: "shrink" | "keep";
  /** `none` removes the tag's own padding. */
  padding?: "default" | "none";
  borderStyle?: "solid" | "dashed";
};
