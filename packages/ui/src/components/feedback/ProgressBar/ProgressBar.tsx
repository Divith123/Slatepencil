"use client";

import { Progress } from "@base-ui/react/progress";
import { isNonEmptyString } from "../../../utilities/guards/guards";
import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { progressBarRecipe } from "./ProgressBar.classes";
import { type ProgressBarEffect, type ProgressBarProps } from "./types/ProgressBarProps";

const styles = progressBarRecipe();

const NO_EFFECTS: readonly ProgressBarEffect[] = [];

export const ProgressBar = ({
  value,
  size = "md",
  className,
  barColor,
  backgroundColor = "none",
  shape = "square",
  effects = NO_EFFECTS,
  minimumFill = "visible",
  ariaLabel,
  onGrowInComplete,
}: ProgressBarProps) => {
  const rounded = shape === "rounded";
  const growIn = effects.includes("grow-in");
  const glint = effects.includes("glint");
  const spring = effects.includes("spring");

  return (
    <Progress.Root
      className={clsx(styles.bar, className)}
      data-size={size}
      data-with-border-radius={rounded || undefined}
      data-grow-in={growIn || undefined}
      aria-label={ariaLabel}
      value={value}
      onAnimationEnd={(event) => {
        if (growIn && event.target === event.currentTarget) {
          onGrowInComplete?.();
        }
      }}
      style={
        {
          "--progress-bar-background-color": backgroundColor,
          ...(isNonEmptyString(barColor) ? { "--progress-bar-color": barColor } : {}),
        } as CSSProperties
      }
    >
      <Progress.Track className={styles.track}>
        <Progress.Indicator
          className={styles.indicator}
          data-with-border-radius={rounded || undefined}
          data-spring-fill={spring || undefined}
          data-nonzero={(minimumFill === "visible" && value > 0) || undefined}
        >
          {glint && <span key={value} className={styles.glint} />}
        </Progress.Indicator>
      </Progress.Track>
    </Progress.Root>
  );
};
