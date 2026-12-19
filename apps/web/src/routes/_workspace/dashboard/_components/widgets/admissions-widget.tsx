import { IconArrowRight, IconUserPlus, MetricRow, Text } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

import type { StageCounts } from "../../_lib/load";
import { STAGES, STAGE_LABELS } from "../../../admissions/_lib/format";
import { WidgetCard } from "../widget-card";

/** The stages worth showing on the board: the road an applicant travels, not the two that end it. */
const PIPELINE = STAGES.filter((stage) => stage !== "declined" && stage !== "withdrawn");

/**
 * The admissions pipeline: how many applicants sit at each stage of the road, so a glance shows
 * where the queue is and what still needs a decision. Empty until someone applies.
 */
export function AdmissionsWidget({ counts }: { counts: StageCounts | null }) {
  const terms = useTerms();
  const total = counts ? PIPELINE.reduce((sum, stage) => sum + (counts[stage] ?? 0), 0) : 0;

  if (!counts || total === 0) {
    return (
      <WidgetCard title={terms.admissions} icon={IconUserPlus}>
        <EmptyList
          mascot="deer"
          width={220}
          title={`No ${lower(terms.admissions)} yet`}
          description={`When someone asks to join, they appear here and you can move them along the ${lower(terms.admissions)} road.`}
          actions={[{ label: `Open ${lower(terms.admissions)}`, href: "/admissions" }]}
        />
      </WidgetCard>
    );
  }

  return (
    <WidgetCard
      title={terms.admissions}
      icon={IconUserPlus}
      action={{ label: `Open ${lower(terms.admissions)}`, href: "/admissions" }}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          {PIPELINE.map((stage, index) => {
            const value = counts[stage] ?? 0;
            const next = PIPELINE[index + 1];
            return (
              <MetricRow
                key={stage}
                startIcon={
                  next ? (
                    <IconArrowRight size={14} color="var(--t-font-color-tertiary)" />
                  ) : undefined
                }
                value={value}
              >
                {STAGE_LABELS[stage]}
              </MetricRow>
            );
          })}
        </div>
        <Text size="sm" color="tertiary">
          {total} in progress across {PIPELINE.length} stages.
        </Text>
      </div>
    </WidgetCard>
  );
}
