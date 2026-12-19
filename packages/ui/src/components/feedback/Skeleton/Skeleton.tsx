"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { type SkeletonProps } from "./types/SkeletonProps";

import { skeletonRecipe } from "./Skeleton.classes";

const styles = skeletonRecipe();

export const Skeleton = ({
  width,
  height,
  borderRadius,
  baseColor,
  highlightColor,
  motion = "shimmer",
  className,
  style,
  render,
  ref,
  ...props
}: SkeletonProps) => {
  return useRender({
    defaultTagName: "span",
    render,
    ref,
    props: {
      "aria-hidden": true,
      ...props,
      "data-skeleton": "",
      "data-animated": motion === "shimmer" || undefined,
      className: clsx(styles.root, className),
      style: {
        width,
        height,
        borderRadius,
        backgroundColor: baseColor,
        "--skeleton-base-color": baseColor,
        "--skeleton-highlight-color": highlightColor,
        ...style,
      } as CSSProperties,
      children: "\u200c",
    },
  });
};
