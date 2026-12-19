import { Button, Text } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { STAGE_LABELS } from "../../_lib/format";
import type { Applicant } from "../../_lib/types";
import { StageTag } from "../stage-tag";

/**
 * Where the application stands: the stage it is at, the place held for it, why it ended, and how
 * to reach the person it became once enrolled. What can be done next lives with the record's own
 * actions, so a move is always in the same place on the screen.
 */
export function PipelineSection({
  applicant,
  canEdit,
  onEnrolled,
}: {
  applicant: Applicant;
  canEdit: boolean;
  onEnrolled: (studentId: string) => void;
}) {
  const terms = useTerms();
  const section = lower(terms.section.one);
  const moves = applicant.nextStages.length;

  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <StageTag stage={applicant.stage} />
        {applicant.offerSectionName ? (
          <Text color="secondary">{`Place held in ${section} ${applicant.offerSectionName}`}</Text>
        ) : null}
      </div>
      {applicant.closedReason !== "" ? (
        <Text color="secondary">{`Reason: ${applicant.closedReason}`}</Text>
      ) : null}
      {applicant.stage === "enrolled" && applicant.studentId ? (
        <Button
          size="sm"
          variant="outline"
          className={"slatepencil-as_flex-start"}
          onClick={() => onEnrolled(applicant.studentId ?? "")}
        >
          {`Open the ${lower(terms.person.one)}'s record`}
        </Button>
      ) : null}
      {canEdit && applicant.stage !== "enrolled" && moves === 0 ? (
        <Text color="tertiary">{`Nothing more to do from ${STAGE_LABELS[applicant.stage]}.`}</Text>
      ) : null}
    </div>
  );
}
