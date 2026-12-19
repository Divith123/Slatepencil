"use client";

import { Collapsible as BaseCollapsible } from "@base-ui/react/collapsible";
import { type AnimationDuration } from "../../../theme";
import { clsx } from "clsx";

import { type AnimationDimension } from "./types/AnimationDimension";
import { type AnimationDurations } from "./types/AnimationDurations";

import { collapsibleRecipe } from "./Collapsible.classes";

const styles = collapsibleRecipe();

type CollapsibleProps = {
  children: React.ReactNode;
  isExpanded: boolean;
  dimension?: AnimationDimension;
  animationDurations?: AnimationDurations;
  /** `clip` hides what is outside the panel while it animates; `visible` lets it overflow. */
  overflow?: "clip" | "visible";
  duration?: AnimationDuration;
};

export const Collapsible = ({
  children,
  isExpanded,
  dimension = "height",
  animationDurations = "default",
  overflow = "clip",
  duration,
}: CollapsibleProps) => {
  const durationStyle =
    animationDurations === "default"
      ? undefined
      : ({
          "--collapsible-opacity-duration": `${animationDurations.opacity}s`,
          "--collapsible-size-duration": `${animationDurations.size}s`,
        } as React.CSSProperties);

  return (
    <BaseCollapsible.Root open={isExpanded}>
      <BaseCollapsible.Panel
        className={clsx(styles.panel, overflow === "clip" && styles.contained)}
        data-dimension={dimension}
        data-duration={duration}
        style={durationStyle}
      >
        {children}
      </BaseCollapsible.Panel>
    </BaseCollapsible.Root>
  );
};
