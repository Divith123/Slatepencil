"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type SectionRootProps } from "../types/SectionRootProps";

import { sectionRootRecipe } from "./SectionRoot.classes";

const styles = sectionRootRecipe();

export const SectionRoot = ({
  align = "left",
  color = "primary",
  width = "full",
  className,
  render,
  ref,
  ...props
}: SectionRootProps) =>
  useRender({
    render,
    ref,
    props: {
      ...props,
      "data-align": align,
      "data-color": color,
      className: clsx(styles.root, width === "full" && styles.fullWidth, className),
    },
  });
