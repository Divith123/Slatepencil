import { Button, MainButton } from "@repo/ui";

interface StepFooterProps {
  onContinue?: () => void;
  disableContinue?: boolean;
  loading?: boolean;
  continueLabel?: string;
  /** A quieter way past an optional step. */
  onSkip?: () => void;
}

/** The step's action: one full-width button, with a quiet skip underneath when the step is optional. */
export function StepFooter({
  onContinue,
  disableContinue = false,
  loading = false,
  continueLabel = "Continue",
  onSkip,
}: StepFooterProps) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_4"
      }
    >
      <MainButton
        type="button"
        width="full"
        color="accent"
        loading={loading}
        disabled={disableContinue}
        onClick={onContinue}
      >
        {continueLabel}
      </MainButton>
      {onSkip ? (
        <Button type="button" variant="ghost" onClick={onSkip}>
          Skip
        </Button>
      ) : null}
    </div>
  );
}
