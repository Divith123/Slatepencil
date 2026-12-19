"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { useMemo } from "react";

import { buttonGroupRecipe } from "./ButtonGroup.classes";
import { ButtonGroupContext } from "./internal/ButtonGroupContext";
import { type ButtonGroupProps } from "./types/ButtonGroupProps";

const styles = buttonGroupRecipe();

export const ButtonGroup = ({
  join = "attached",
  frame = "none",
  className,
  children,
  variant,
  size,
  color,
  render,
  ref,
  ...props
}: ButtonGroupProps) => {
  const element = useRender({
    render,
    ref,
    props: {
      role: "group",
      "data-attached": join === "attached" || undefined,
      "data-framed": frame === "outline" || undefined,
      ...props,
      className: clsx(styles.container, className),
      children,
    },
  });

  const contextValue = useMemo(() => ({ variant, color, size }), [variant, color, size]);

  return <ButtonGroupContext value={contextValue}>{element}</ButtonGroupContext>;
};
