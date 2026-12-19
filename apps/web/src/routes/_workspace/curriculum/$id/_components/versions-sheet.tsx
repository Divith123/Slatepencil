import { useState } from "react";
import type { SyllabusDetailDto, SyllabusTopicDto } from "@/lib/domain/curriculum";
import { Button, DetailSection, Tag, Text } from "@repo/ui";

import { useFormatDate } from "@/lib/time/date-format-context";
import { relativeTime } from "@/lib/time/dates";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchVersion } from "../../_lib/curriculum-api";

const STATUS = {
  draft: { label: "Draft", color: "sky" },
  published: { label: "In force", color: "green" },
  superseded: { label: "Replaced", color: "gray" },
} as const;

/** Every version of the plan, newest first; any one opens to show its topics as they stood. */
export function VersionsSheet({ syllabus }: { syllabus: SyllabusDetailDto }) {
  const formatDate = useFormatDate();
  const fail = useFailureToast();
  const [open, setOpen] = useState<{ version: number; topics: SyllabusTopicDto[] } | null>(null);

  async function show(version: number) {
    if (open?.version === version) return setOpen(null);
    try {
      setOpen({ version, topics: await fetchVersion(syllabus.id, version) });
    } catch (failure) {
      fail(failure);
    }
  }

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-ov-y_auto"}>
      {syllabus.versions.map((version) => {
        const status = STATUS[version.status];
        return (
          <DetailSection
            key={version.id}
            title={`Version ${version.version}`}
            count={version.topicCount}
          >
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_3"
              }
            >
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
                }
              >
                <Tag color={status.color} weight="medium">
                  {status.label}
                </Tag>
                <Text color="secondary">
                  {version.publishedAt
                    ? `Published ${relativeTime(version.publishedAt)} by ${version.publishedByName}`
                    : `Started by ${version.createdByName}`}
                </Text>
              </div>
              {version.note ? <Text>{version.note}</Text> : null}
              {version.status !== "draft" ? (
                <Button variant="ghost" onClick={() => void show(version.version)}>
                  {open?.version === version.version ? "Hide its topics" : "Show its topics"}
                </Button>
              ) : null}
              {open?.version === version.version ? (
                <ol
                  className={
                    "slatepencil-m_0 slatepencil-ps_5 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
                  }
                >
                  {open.topics.map((topic) => (
                    <li key={topic.id}>
                      <Text>{`${topic.unit}: ${topic.title}`}</Text>
                      {topic.plannedBy ? (
                        <Text color="tertiary">{` · by ${formatDate(topic.plannedBy)}`}</Text>
                      ) : null}
                    </li>
                  ))}
                </ol>
              ) : null}
            </div>
          </DetailSection>
        );
      })}
    </div>
  );
}
