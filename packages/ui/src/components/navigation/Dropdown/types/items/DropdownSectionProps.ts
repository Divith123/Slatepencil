import { type ComponentPropsWithRef, type ReactNode } from "react";

export type DropdownSectionProps = ComponentPropsWithRef<"div"> & {
  label?: ReactNode;
  /** `scroll` caps the section's height and scrolls it. */
  overflow?: "visible" | "scroll";
  columns?: number;
};
