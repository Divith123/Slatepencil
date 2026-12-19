"use client";

import { type ComponentPropsWithRef } from "react";

import { useIsMobile } from "../../../../utilities/responsive/hooks/useIsMobile";

import { stepBarRecipe } from "../StepBar.classes";

const styles = stepBarRecipe();

export type StepProps = ComponentPropsWithRef<"div"> & {
  /** Text shown next to the step number. */
  label: string;
  /** Set by `StepBar`. */
  index?: number;
  /** Set by `StepBar`. */
  isLast?: boolean;
  /** Set by `StepBar`. */
  activeStep?: number;
};

/** One step of a `StepBar`. Children render after the label while the step is current or done. */
export const Step = ({
  label,
  index = 0,
  isLast = false,
  activeStep = 0,
  children,
  className,
  ...props
}: StepProps) => {
  const isMobile = useIsMobile();
  const state = activeStep === index ? "current" : activeStep > index ? "previous" : "next";

  return (
    <div
      {...props}
      className={className ? `${styles.step} ${className}` : styles.step}
      data-state={state}
      data-last={isLast || undefined}
    >
      <span className={styles.circle} data-state={state}>
        {state === "previous" ? (
          <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 52 52"
            width={28}
            height={28}
            aria-hidden
          >
            <path
              className={styles.check}
              fill="none"
              strokeWidth={4}
              d="M14 27l7.8 7.8L38 14"
              pathLength="1"
            />
          </svg>
        ) : (
          <span className={styles.index}>{index + 1}</span>
        )}
      </span>
      <span className={styles.label}>{label}</span>
      {!isLast && !isMobile && <span className={styles.line} aria-hidden />}
      {state !== "next" && children}
    </div>
  );
};
