import { useState } from "react";

import type { QuestionDetailDto, QuestionVersionDto } from "@/lib/domain/questions";
import { Button, DetailSection, Tag, Text } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";
import { VERSION_STATUS } from "../../_lib/format";
import { QuestionReader } from "./question-reader";

const STACK =
  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_3";
const LINE =
  "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2";

function whoAndWhen(version: QuestionVersionDto): string {
  if (version.status === "in-review" && version.submittedAt)
    return `Sent for review ${relativeTime(version.submittedAt)} by ${version.submittedByName}`;
  if ((version.status === "approved" || version.status === "superseded") && version.reviewedAt)
    return `Approved ${relativeTime(version.reviewedAt)} by ${version.reviewedByName}`;
  return `Started by ${version.createdByName}`;
}

/** Every version of the question, newest first; any one opens to read as it stood. */
export function VersionsSheet({ question }: { question: QuestionDetailDto }) {
  const [openVersion, setOpenVersion] = useState<number | null>(null);

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-ov-y_auto"}>
      {question.versions.map((version) => {
        const status = VERSION_STATUS[version.status];
        const shown = openVersion === version.version;
        return (
          <DetailSection key={version.id} title={`Version ${version.version}`}>
            <div className={STACK}>
              <div className={LINE}>
                <Tag color={status.color} weight="medium">
                  {status.label}
                </Tag>
                {version.selfApproved ? (
                  <Tag color="amber" weight="medium">
                    Approved by its writer
                  </Tag>
                ) : null}
                <Text color="secondary">{whoAndWhen(version)}</Text>
              </div>
              {version.reviewNote ? (
                <Text color="secondary">{`Note: ${version.reviewNote}`}</Text>
              ) : null}
              <Button
                variant="ghost"
                onClick={() => setOpenVersion(shown ? null : version.version)}
              >
                {shown ? "Hide this version" : "Read this version"}
              </Button>
              {shown ? <QuestionReader version={version} /> : null}
            </div>
          </DetailSection>
        );
      })}
    </div>
  );
}
