"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithoutRef, type ReactNode } from "react";

import { cardContentRecipe } from "./CardContent.classes";

const styles = cardContentRecipe();

type CardContentProps = {
  children?: ReactNode;
  className?: string;
  /** `line` draws a rule under the section. */
  divider?: "line" | "none";
  /** `clickable` makes the row a target; `highlight` also tints it under the pointer. */
  interaction?: "none" | "clickable" | "highlight";
} & ComponentPropsWithoutRef<"div">;

export const CardContent = ({
  children,
  className,
  divider,
  interaction = "none",
  ...rest
}: CardContentProps) => {
  return (
    <div
      className={clsx(styles.cardContent, className)}
      data-divider={divider === "line" || undefined}
      data-clickable={interaction !== "none" || undefined}
      data-hover-highlight={interaction === "highlight" || undefined}
      {...rest}
    >
      {children}
    </div>
  );
};
