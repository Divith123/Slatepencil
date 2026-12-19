"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type VisuallyHiddenProps } from "./types/VisuallyHiddenProps";

import { visuallyHiddenRecipe } from "./VisuallyHidden.classes";

const styles = visuallyHiddenRecipe();

export const VisuallyHidden = ({ render, ref, className, ...props }: VisuallyHiddenProps) => {
  return useRender({
    defaultTagName: "span",
    render,
    ref,
    props: { ...props, className: clsx(styles.root, className) },
  });
};
