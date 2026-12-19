import { IconSend } from "@repo/ui";

import type { RecordSection } from "@/routes/_components/records/activity/record-tabs";
import type { ApplicantRecord } from "../../_lib/use-applicant-record";
import type { Applicant } from "../../_lib/types";
import { PapersSection } from "./papers-section";
import { PipelineSection } from "./pipeline-section";

/**
 * What an applicant's record has of its own: where the application stands and the papers to check,
 * as the first tab before the ones every record shares.
 */
export function applicantSections({
  record,
  applicant,
  canEdit,
  onEnrolled,
}: {
  record: ApplicantRecord;
  applicant: Applicant;
  canEdit: boolean;
  onEnrolled: (studentId: string) => void;
}): RecordSection[] {
  return [
    {
      id: "application",
      label: "Application",
      icon: IconSend,
      count:
        applicant.papers.total > 0 ? applicant.papers.total - applicant.papers.verified : undefined,
      content: (
        <>
          <PipelineSection applicant={applicant} canEdit={canEdit} onEnrolled={onEnrolled} />
          <PapersSection record={record} applicant={applicant} canEdit={canEdit} />
        </>
      ),
    },
  ];
}
