import { percentOf, type Progress } from "@/lib/domain/curriculum";
import { ProgressBar, Text } from "@repo/ui";

/** How far a plan is taught, in one line: covered of total, and how many are behind. */
function progressText(progress: Progress): string {
  if (progress.total === 0) return "No topics yet";
  const covered = `${progress.covered} of ${progress.total} covered`;
  return progress.behind > 0 ? `${covered}, ${progress.behind} behind` : covered;
}

/** A bar of the share covered, and the line that says it, red when topics are behind. */
export function ProgressLine({ progress, label }: { progress: Progress; label: string }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1"
      }
    >
      <ProgressBar
        value={percentOf(progress.covered, progress.total)}
        size="sm"
        shape="rounded"
        barColor="var(--t-accent-accent9)"
        backgroundColor="var(--t-background-tertiary)"
        ariaLabel={label}
      />
      <Text color={progress.behind > 0 ? "danger" : "secondary"}>{progressText(progress)}</Text>
    </div>
  );
}
