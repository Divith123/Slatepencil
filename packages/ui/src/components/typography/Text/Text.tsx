"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { isDefined } from "../../../utilities/guards/isDefined";

import { textRecipe } from "./Text.classes";
import { type TextProps } from "./types/TextProps";

export const Text = ({
  render,
  overflow,
  lineClamp,
  size,
  color,
  weight,
  textCase,
  className,
  style,
  ref,
  ...props
}: TextProps) => {
  const shouldClamp = isDefined(lineClamp) && Number.isInteger(lineClamp) && lineClamp > 0;

  return useRender({
    render,
    ref,
    props: {
      ...props,
      "data-size": size,
      "data-color": color,
      "data-weight": weight,
      "data-caps": textCase === "caps" || undefined,
      className: clsx(
        textRecipe({
          overflow: overflow === "ellipsis" ? "ellipsis" : undefined,
          lineClamp: shouldClamp,
        }),
        className,
      ),
      style: shouldClamp
        ? ({
            ...style,
            "--text-line-clamp": lineClamp,
          } as CSSProperties)
        : style,
    },
  });
};
