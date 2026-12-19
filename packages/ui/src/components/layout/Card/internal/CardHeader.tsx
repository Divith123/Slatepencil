"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithoutRef } from "react";

import { cardHeaderRecipe } from "./CardHeader.classes";

const styles = cardHeaderRecipe();

type CardHeaderProps = ComponentPropsWithoutRef<"div">;

export const CardHeader = ({ children, className, ...rest }: CardHeaderProps) => {
  return (
    <div className={clsx(styles.cardHeader, className)} {...rest}>
      {children}
    </div>
  );
};
