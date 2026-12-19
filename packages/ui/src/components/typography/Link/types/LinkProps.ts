import { type ComponentPropsWithRef } from "react";

export type LinkProps = ComponentPropsWithRef<"a"> & {
  /** Colour of the anchored text. */
  color?: "primary" | "danger";
  /** When the underline shows up. */
  underline?: "always" | "hover" | "none";
};
