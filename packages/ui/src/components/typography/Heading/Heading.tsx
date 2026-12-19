"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { headingRecipe } from "./Heading.classes";
import { type HeadingProps } from "./types/HeadingProps";

export const Heading = ({
  level = 2,
  size = "md",
  color = "primary",
  render,
  ref,
  className,
  ...props
}: HeadingProps) =>
  useRender({
    defaultTagName: `h${level}`,
    render,
    ref,
    props: {
      ...props,
      "data-size": size,
      "data-color": color,
      className: clsx(headingRecipe(), className),
    },
  });
