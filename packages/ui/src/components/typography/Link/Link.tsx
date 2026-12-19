"use client";

import { clsx } from "clsx";

import { linkRecipe } from "./Link.classes";
import { type LinkProps } from "./types/LinkProps";

export const Link = ({
  color = "primary",
  underline = "hover",
  className,
  children,
  ...props
}: LinkProps) => (
  <a {...props} className={clsx(linkRecipe({ color, underline }), className)}>
    {children}
  </a>
);
