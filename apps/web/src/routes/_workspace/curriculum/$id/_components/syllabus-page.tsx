import { useState } from "react";
import { useRouter } from "@/lib/nav";
import type { SyllabusDetailDto } from "@/lib/domain/curriculum";
import {
  Button,
  DetailSection,
  Heading,
  IconBook,
  IconCalendar,
  IconChartBar,
  IconEdit,
  IconLayers,
  IconSchool,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { removeSyllabus } from "../../_lib/curriculum-api";
import { ProgressLine } from "../../_components/progress";
import { PlanEditor } from "./plan-editor";
import { ProgressSheet } from "./progress-sheet";
import { VersionsSheet } from "./versions-sheet";

/**
 * One syllabus: what it is and how far it is taught on the left, and on the right each section's
 * progress, the plan (written here by those who teach it) and every version of it.
 */
export function SyllabusPage({
  initial,
  initialTab,
}: {
  initial: SyllabusDetailDto;
  initialTab?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const fail = useFailureToast();
  const [syllabus, setSyllabus] = useState(initial);
  const [removing, setRemoving] = useState(false);
  const [busy, runBusy] = useBusy();
  const title = `${syllabus.subject.name}, ${syllabus.class.name}`;
  usePageTitle(title);

  async function remove() {
    await runBusy(async () => {
      try {
        await removeSyllabus(syllabus.id);
        router.push("/curriculum");
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const aside = (
    <>
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"}
      >
        <Heading level={2} size="lg">
          {title}
        </Heading>
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1.5"}>
          {syllabus.published === null ? (
            <Tag color="gray" weight="medium">
              Not published
            </Tag>
          ) : (
            <Tag color="green" weight="medium">{`Version ${syllabus.published}`}</Tag>
          )}
          {syllabus.hasDraft ? (
            <Tag color="sky" weight="medium">
              Draft
            </Tag>
          ) : null}
          {syllabus.year.locked ? (
            <Tag color="gray" weight="medium">
              Year closed
            </Tag>
          ) : null}
        </div>
      </div>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconBook />} label={terms.subject.one}>
          {syllabus.subject.name}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconSchool />} label={terms.group.one}>
          {syllabus.sectionCount > 1
            ? `${syllabus.class.name}, ${syllabus.sectionCount} ${lower(terms.section.many)}`
            : syllabus.class.name}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label={terms.academicYear.one}>
          {syllabus.year.name}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconLayers />} label="Topics">
          {String(syllabus.topics.length)}
        </PropertyList.Property>
      </PropertyList.Root>
      <DetailSection title="Progress">
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_3"
          }
        >
          <ProgressLine
            progress={syllabus.progress}
            label={`Progress across every ${lower(terms.section.one)}`}
          />
          <Text color="tertiary">
            {`Across ${syllabus.sectionCount === 1 ? `the ${lower(terms.group.one)}` : `${syllabus.sectionCount} ${lower(terms.section.many)}`}. A topic is behind once its planned day has passed and it has not been taught.`}
          </Text>
        </div>
      </DetailSection>
      {syllabus.can.remove ? (
        <div className={"slatepencil-p_3"}>
          <Button variant="ghost" color="danger" onClick={() => setRemoving(true)}>
            Remove syllabus
          </Button>
        </div>
      ) : null}
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Syllabus"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          {
            id: "progress",
            label: "Progress",
            icon: IconChartBar,
            content: <ProgressSheet syllabus={syllabus} onChanged={setSyllabus} />,
          },
          ...(syllabus.can.plan
            ? [
                {
                  id: "plan",
                  label: "Plan",
                  icon: IconEdit,
                  content: <PlanEditor syllabus={syllabus} onChanged={setSyllabus} />,
                },
              ]
            : []),
          {
            id: "versions",
            label: "Versions",
            icon: IconLayers,
            content: <VersionsSheet syllabus={syllabus} />,
          },
        ]}
      />
      <ConfirmDialog
        open={removing}
        title={`Remove the syllabus for ${title}?`}
        body="Every version goes with it, and every topic marked taught."
        confirmLabel="Remove"
        tone="danger"
        busy={busy}
        onCancel={() => setRemoving(false)}
        onConfirm={() => void remove()}
      />
    </>
  );
}
