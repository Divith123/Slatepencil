import { useEffect, useMemo, useState } from "react";

import { DetailSection, NumberStepper, Tag, Text, Form } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import type { DayPlanStart } from "@/lib/time/day-plan";
import { generatePeriods, type DayPlan } from "../../_lib/timetable-api";
import { timeRange, type Period } from "../../_lib/types";
import { TimeField } from "./period-fields";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";

const NO_BREAK = "none";

/**
 * Lays out the whole school day from a few answers: when it starts, how many lessons of what
 * length, and where the break falls. The day is shown as it is typed, before anything is saved.
 */
export function DayPlanPanel({
  initial,
  onCreated,
  onClose,
}: {
  /** The day to start from: the hours the institution keeps, fitted to its kind. */
  initial: DayPlanStart;
  onCreated: (created: Period[]) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const one = lower(terms.period.one);
  const many = lower(terms.period.many);
  const [start, setStart] = useState<string | null>(initial.start);
  const [lessons, setLessons] = useState(initial.lessons);
  const [lessonMinutes, setLessonMinutes] = useState(initial.lessonMinutes);
  const [breakAfter, setBreakAfter] = useState(
    initial.breakAfter === null ? NO_BREAK : String(initial.breakAfter),
  );
  const [breakMinutes, setBreakMinutes] = useState(initial.breakMinutes);
  const [preview, setPreview] = useState<Period[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  const hasBreak = breakAfter !== NO_BREAK && Number(breakAfter) < lessons;
  const plan = useMemo<DayPlan | null>(
    () =>
      start === null
        ? null
        : {
            start,
            lessons,
            lessonMinutes,
            ...(hasBreak ? { breakAfter: Number(breakAfter), breakMinutes } : {}),
          },
    [start, lessons, lessonMinutes, hasBreak, breakAfter, breakMinutes],
  );

  useEffect(() => {
    if (plan === null) return;
    let current = true;
    const timer = setTimeout(() => {
      generatePeriods(plan, true)
        .then((day) => {
          if (!current) return;
          setPreview(day);
          setProblem(null);
        })
        .catch((failure: unknown) => {
          if (!current) return;
          setPreview(null);
          setProblem(failure instanceof Error ? failure.message : "That day cannot be laid out.");
        });
    }, 250);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [plan]);

  async function submit() {
    if (plan === null) return setProblem(`Enter when the first ${one} starts.`);
    await runBusy(async () => {
      try {
        onCreated(await generatePeriods(plan, false));
      } catch (failure) {
        setProblem(failure instanceof Error ? failure.message : "The day could not be laid out.");
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title="Set up the day"
      submitLabel={`Create ${lower(terms.period.many)}`}
      busy={busy}
      submitDisabled={preview === null}
      error={problem}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <TimeField label="Starts" value={start} onChange={setStart} />
        <Form.Item field="day-plan-lessons" label={terms.period.many}>
          <NumberStepper
            size="md"
            aria-label={`Number of ${many}`}
            min={1}
            max={14}
            value={lessons}
            onValueChange={(next) => setLessons(Math.round(next ?? 1))}
          />
        </Form.Item>
        <Form.Item field="day-plan-lessonMinutes" label="Length">
          <NumberStepper
            size="md"
            aria-label={`Minutes in a ${one}`}
            min={10}
            max={180}
            step={5}
            value={lessonMinutes}
            onValueChange={(next) => setLessonMinutes(Math.round(next ?? 40))}
          />
        </Form.Item>
        <Form.Item field="day-plan-breakAfter" label="Break">
          <OptionSelect
            label="Break comes"
            value={breakAfter}
            options={[
              { value: NO_BREAK, label: "No break" },
              ...Array.from({ length: Math.max(0, lessons - 1) }, (_, index) => ({
                value: String(index + 1),
                label: `After ${one} ${index + 1}`,
              })),
            ]}
            onChange={(next) => setBreakAfter(next ?? NO_BREAK)}
          />
        </Form.Item>
        {hasBreak ? (
          <Form.Item field="day-plan-breakMinutes" label="Break length">
            <NumberStepper
              size="md"
              aria-label="Minutes in the break"
              min={5}
              max={120}
              step={5}
              value={breakMinutes}
              onValueChange={(next) => setBreakMinutes(Math.round(next ?? 20))}
            />
          </Form.Item>
        ) : null}
      </div>

      <DetailSection title="The day" count={preview?.length}>
        {preview?.map((slot) => (
          <div
            key={slot.id}
            className={
              "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
            }
          >
            <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
              <Text weight="medium">{slot.name}</Text>
              {slot.isBreak ? (
                <Tag color="gray" weight="medium">
                  Break
                </Tag>
              ) : null}
            </div>
            <Text color="tertiary">{timeRange(slot)}</Text>
          </div>
        ))}
      </DetailSection>
    </FormPanel>
  );
}
