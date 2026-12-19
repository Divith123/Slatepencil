"use client";

import { useRender } from "@base-ui/react/use-render";
import { isString } from "../../../utilities/guards/guards";
import { clsx } from "clsx";
import { useId } from "react";

import { ProgressRing } from "../../feedback/ProgressRing/ProgressRing";
import { isDefined } from "../../../utilities/guards/isDefined";

import { metricRowRecipe } from "./MetricRow.classes";
import { type MetricRowProps } from "./types/MetricRowProps";

const styles = metricRowRecipe();

export const MetricRow = ({
  children,
  startIcon,
  value,
  progress,
  progressColor,
  progressValueText,
  render,
  ref,
  className,
  ...props
}: MetricRowProps) => {
  const labelId = useId();

  return useRender({
    render,
    ref,
    props: {
      ...props,
      className: clsx(styles.row, className),
      children: (
        <>
          <div className={styles.label}>
            {isDefined(startIcon) && (
              <span className={styles.icon} aria-hidden="true">
                {startIcon}
              </span>
            )}
            <span id={labelId}>{children}</span>
          </div>
          {isDefined(progress) ? (
            <ProgressRing
              value={progress}
              size="sm"
              barColor={progressColor}
              aria-labelledby={labelId}
              aria-valuetext={progressValueText ?? (isString(value) ? value : undefined)}
            >
              {value}
            </ProgressRing>
          ) : (
            <span>{value}</span>
          )}
        </>
      ),
    },
  });
};
