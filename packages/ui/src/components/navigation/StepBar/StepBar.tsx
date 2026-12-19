"use client";

import { Children, cloneElement, isValidElement, type ComponentPropsWithRef } from "react";

import { useIsMobile } from "../../../utilities/responsive/hooks/useIsMobile";

import { stepBarRecipe } from "./StepBar.classes";
import { Step, type StepProps } from "./internal/Step";

const styles = stepBarRecipe();

export type StepBarProps = ComponentPropsWithRef<"div"> & {
  /** Zero-based index of the current step. Steps before it are done; `-1` means none has started. */
  activeStep: number;
};

/** A horizontal progress bar of numbered steps. On narrow screens only the current step shows. */
const StepBarRoot = ({ activeStep, children, className, ...props }: StepBarProps) => {
  const isMobile = useIsMobile();
  const count = Children.count(children);

  return (
    <div {...props} className={className ? `${styles.bar} ${className}` : styles.bar}>
      {Children.map(children, (child, index) => {
        if (!isValidElement<StepProps>(child)) return null;
        if (child.type !== Step) return child;
        // Mobile shows the active step only, or the first when none is active yet.
        if (isMobile && (activeStep === -1 ? index !== 0 : index !== activeStep)) return null;
        return cloneElement(child, { index, isLast: index === count - 1, activeStep });
      })}
    </div>
  );
};

export const StepBar = Object.assign(StepBarRoot, { Step });
