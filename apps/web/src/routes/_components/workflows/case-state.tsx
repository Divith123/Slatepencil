import { CASE_STATE_LABEL, type CaseDto, type CaseState } from "@/lib/domain/workflows";
import { Tag } from "@repo/ui";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

const COLOR: Record<CaseState, TagColor> = {
  pending: "amber",
  approved: "green",
  rejected: "red",
  cancelled: "gray",
};

/** Where a request stands, and a warning beside it when it has stalled. */
export function CaseStateTag({ state, stalled }: { state: CaseState; stalled?: boolean }) {
  return (
    <>
      <Tag color={COLOR[state]} weight="medium" overflow="keep">
        {CASE_STATE_LABEL[state]}
      </Tag>
      {stalled && state === "pending" ? (
        <Tag color="red" weight="medium" overflow="keep">
          Stalled
        </Tag>
      ) : null}
    </>
  );
}

/** `Step 2 of 3: Principal`, or the end of it. */
export const stepLine = (
  one: Pick<CaseDto, "state" | "step" | "stepCount" | "stepName">,
): string =>
  one.state === "pending" ? `Step ${one.step} of ${one.stepCount}: ${one.stepName}` : "";
