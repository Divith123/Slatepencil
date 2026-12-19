"use client";

import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { useThemeColorScheme } from "../../../theme";

import { coverCardRecipe } from "./CoverCard.classes";
import { type CoverCardProps } from "./types/CoverCardProps";

const styles = coverCardRecipe();

const DEFAULT_HEIGHT = 150;

export const CoverCard = ({
  lightSrc,
  darkSrc,
  height = DEFAULT_HEIGHT,
  className,
  style,
  ...props
}: CoverCardProps) => {
  const colorScheme = useThemeColorScheme();

  return (
    <div
      {...props}
      className={clsx(styles.root, className)}
      style={{ ...style, blockSize: height } as CSSProperties}
    >
      <img
        className={styles.image}
        src={colorScheme === "dark" ? darkSrc : lightSrc}
        alt=""
        aria-hidden
      />
    </div>
  );
};
