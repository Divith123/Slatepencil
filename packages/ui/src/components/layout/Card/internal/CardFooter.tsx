"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithoutRef } from "react";

import { cardFooterRecipe } from "./CardFooter.classes";

const styles = cardFooterRecipe();

type CardFooterProps = ComponentPropsWithoutRef<"div"> & {
  /** `none` drops the rule above the footer. */
  divider?: "line" | "none";
};

export const CardFooter = ({ children, className, divider, ...rest }: CardFooterProps) => {
  return (
    <div
      className={clsx(styles.cardFooter, className)}
      data-no-divider={divider === "none" || undefined}
      {...rest}
    >
      {children}
    </div>
  );
};
