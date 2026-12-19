"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithoutRef, type CSSProperties } from "react";
import { isDefined } from "../../../../utilities/guards/isDefined";

import { cardRecipe } from "../Card.classes";

const styles = cardRecipe();

type CardRootProps = ComponentPropsWithoutRef<"div"> & {
  width?: "auto" | "full";
  /** `rounded` uses the medium radius instead of the card default. */
  corners?: "default" | "rounded";
  backgroundColor?: string;
};

export const CardRoot = ({
  children,
  className,
  width,
  corners,
  backgroundColor,
  style,
  ...rest
}: CardRootProps) => {
  return (
    <div
      className={clsx(styles.card, className)}
      data-width={width}
      data-rounded={corners === "rounded" || undefined}
      style={
        isDefined(backgroundColor)
          ? ({
              ...style,
              "--card-background-color": backgroundColor,
            } as CSSProperties)
          : style
      }
      {...rest}
    >
      {children}
    </div>
  );
};
