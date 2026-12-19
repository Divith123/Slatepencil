import type { ErrorMap } from "../../../_lib/institution/validation";
import { StepFooter } from "./step-footer";

interface StepActionsProps {
  onContinue: () => void;
  errors: ErrorMap;
  continueLabel?: string;
  /** Set while the step's single required choice is still unanswered. */
  disableContinue?: boolean;
}

/** Continue, disabled while the step still has validation errors. */
export function StepActions({
  onContinue,
  errors,
  continueLabel = "Continue",
  disableContinue = false,
}: StepActionsProps) {
  return (
    <StepFooter
      onContinue={onContinue}
      disableContinue={disableContinue || Object.keys(errors).length > 0}
      continueLabel={continueLabel}
    />
  );
}
