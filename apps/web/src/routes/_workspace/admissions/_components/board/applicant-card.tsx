import { Tag, Text } from "@repo/ui";

import { ageText, daysSince, sinceWhen } from "../../_lib/board-state";
import { ENDING, SOURCE_LABELS } from "../../_lib/format";
import { type Applicant } from "../../_lib/types";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/** What a card on the board says about an applicant: who, for what, how to reach them and how long. */
export function ApplicantCard({ item: applicant }: { item: Applicant }) {
  const open = applicant.stage !== "enrolled" && !ENDING.includes(applicant.stage);
  const reach = applicant.phone || applicant.email || applicant.guardianName;
  return (
    <>
      <Text weight="medium" color="primary" className={"slatepencil-d_block slatepencil-pr_6"}>
        {fullName(applicant)}
      </Text>
      {applicant.className ? (
        <Text color="secondary" className={"slatepencil-d_block"}>
          {applicant.className}
        </Text>
      ) : null}
      {reach ? (
        <Text color="tertiary" className={"slatepencil-d_block"}>
          {reach}
        </Text>
      ) : null}
      <span
        className={
          "slatepencil-mt_1 slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_1"
        }
      >
        {applicant.papers.total > 0 ? (
          <Tag
            color={applicant.papers.verified === applicant.papers.total ? "green" : "gray"}
          >{`${applicant.papers.verified}/${applicant.papers.total} papers`}</Tag>
        ) : null}
        {applicant.offerSectionName ? (
          <Tag color="amber">{`Place in ${applicant.offerSectionName}`}</Tag>
        ) : null}
        {applicant.stage === "enquiry" ? (
          <Tag color="gray">{SOURCE_LABELS[applicant.source]}</Tag>
        ) : null}
        {open ? <Text color="tertiary">{ageText(daysSince(sinceWhen(applicant)))}</Text> : null}
        {applicant.closedReason !== "" ? (
          <Text color="tertiary">{applicant.closedReason}</Text>
        ) : null}
      </span>
    </>
  );
}
