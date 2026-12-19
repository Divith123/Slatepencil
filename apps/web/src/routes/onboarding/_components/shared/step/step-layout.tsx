import type { ReactNode } from "react";

import { StepHeading } from "./step-heading";
import { StepItem } from "./step-item";

interface StepLayoutProps {
  title: string;
  subtitle?: string;
  /** The primary action under the form. */
  footer?: ReactNode;
  children: ReactNode;
}

/** The column every step shares: heading, form, then the action, each entering in turn. */
export function StepLayout({ title, subtitle, footer, children }: StepLayoutProps) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-w_440px slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-gap_16 smDown:slatepencil-gap_8"
      }
    >
      <StepHeading title={title} subtitle={subtitle} />
      <StepItem
        index={2}
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
      >
        {children}
      </StepItem>
      {footer ? <StepItem index={3}>{footer}</StepItem> : null}
    </div>
  );
}
