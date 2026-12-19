"use client";

import { Progress } from "@base-ui/react/progress";
import { clamp } from "@base-ui/utils/clamp";
import { isNonEmptyString } from "../../../utilities/guards/guards";
import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { isDefined } from "../../../utilities/guards/isDefined";

import { progressRingRecipe } from "./ProgressRing.classes";
import { type ProgressRingProps } from "./types/ProgressRingProps";

const styles = progressRingRecipe();

const RING_SIZE = { sm: 14, md: 16 };
const STROKE_WIDTH = 2;

export const ProgressRing = ({
  value,
  size = "md",
  barColor,
  children,
  className,
  style,
  "aria-valuetext": ariaValueText,
  ...props
}: ProgressRingProps) => {
  const clampedValue = clamp(value, 0, 100);
  const boundedValue = Number.isNaN(clampedValue) ? 0 : clampedValue;
  const diameter = RING_SIZE[size];
  const radius = (diameter - STROKE_WIDTH) / 2;
  const circumference = 2 * Math.PI * radius;

  return (
    <Progress.Root
      {...props}
      value={boundedValue}
      min={0}
      max={100}
      getAriaValueText={(formattedValue) =>
        isNonEmptyString(ariaValueText) ? ariaValueText : formattedValue
      }
      className={clsx(styles.root, className)}
      style={
        {
          ...(isDefined(barColor) ? { "--progress-ring-color": barColor } : {}),
          ...style,
        } as CSSProperties
      }
    >
      {isRenderableSlot(children) && <span>{children}</span>}
      <svg
        className={styles.ring}
        width={diameter}
        height={diameter}
        viewBox={`0 0 ${diameter} ${diameter}`}
        aria-hidden="true"
        focusable="false"
      >
        <circle
          className={styles.track}
          cx={diameter / 2}
          cy={diameter / 2}
          r={radius}
          strokeWidth={STROKE_WIDTH}
        />
        <circle
          className={styles.indicator}
          cx={diameter / 2}
          cy={diameter / 2}
          r={radius}
          strokeWidth={STROKE_WIDTH}
          strokeDasharray={circumference}
          strokeDashoffset={circumference - (boundedValue / 100) * circumference}
          strokeLinecap="round"
        />
      </svg>
    </Progress.Root>
  );
};
