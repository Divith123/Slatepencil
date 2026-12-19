import type { SyllabusDetailDto, SyllabusTopicDto } from "@/lib/domain/curriculum";
import { Checkbox, Heading, Section, Text } from "@repo/ui";

import { usePhrase } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { markCovered } from "../../_lib/curriculum-api";
import { ProgressLine } from "../../_components/progress";

/**
 * Where each section stands against the plan in force: its progress, and every topic with a box
 * the person teaching it ticks once it is taught. A topic past its planned day and not taught is
 * marked as behind.
 */
export function ProgressSheet({
  syllabus,
  onChanged,
}: {
  syllabus: SyllabusDetailDto;
  onChanged: (next: SyllabusDetailDto) => void;
}) {
  const say = usePhrase();
  const formatDate = useFormatDate();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();

  if (syllabus.published === null) {
    return (
      <div className={"slatepencil-p_6"}>
        <Text color="secondary">
          Progress is followed once the plan is published. Until then it is a draft only its
          planners see.
        </Text>
      </div>
    );
  }

  async function toggle(sectionId: string | null, topic: SyllabusTopicDto, covered: boolean) {
    await runBusy(async () => {
      try {
        onChanged(await markCovered(syllabus.id, { lineage: topic.lineage, sectionId, covered }));
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <div
      className={
        "slatepencil-d_grid slatepencil-grid-tc_repeat(auto-fill,_minmax(320px,_1fr)) slatepencil-ai_start slatepencil-gap_6 slatepencil-p_6 slatepencil-ov-y_auto mdDown:slatepencil-p_4"
      }
    >
      {syllabus.sections.map((section) => {
        const marks = new Map(section.covered.map((one) => [one.lineage, one]));
        const name = section.name
          ? `${syllabus.class.name} · ${section.name}`
          : syllabus.class.name;
        return (
          <Section.Root key={section.sectionId ?? "class"}>
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
              <Heading level={3} size="md">
                {name}
              </Heading>
              <Text color="tertiary">
                {section.teachers.length > 0
                  ? section.teachers.join(", ")
                  : say("Nobody teaches it here on the timetable yet")}
              </Text>
              <ProgressLine progress={section.progress} label={`${name} progress`} />
            </div>
            <ul
              aria-label={`Topics for ${name}`}
              className={
                "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
              }
            >
              {syllabus.topics.map((topic) => {
                const mark = marks.get(topic.lineage);
                const behind =
                  !mark && topic.plannedBy !== null && topic.plannedBy < syllabus.today;
                const when = mark
                  ? `Taught ${formatDate(mark.coveredOn)}, ${mark.markedByName}`
                  : topic.plannedBy
                    ? `${behind ? "Was due" : "By"} ${formatDate(topic.plannedBy)}`
                    : "No day planned";
                return (
                  <li key={topic.lineage}>
                    <Checkbox
                      checked={mark !== undefined}
                      disabled={!section.canMark || busy}
                      color="success"
                      onCheckedChange={(next) =>
                        void toggle(section.sectionId, topic, next === true)
                      }
                    >
                      <span className={"slatepencil-d_flex slatepencil-flex-d_column"}>
                        <Text>{topic.title}</Text>
                        <Text
                          color={behind ? "danger" : "tertiary"}
                        >{`${topic.unit} · ${when}`}</Text>
                      </span>
                    </Checkbox>
                  </li>
                );
              })}
            </ul>
          </Section.Root>
        );
      })}
    </div>
  );
}
