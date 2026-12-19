import { useState } from "react";

import { DetailSection, Input, Text, Form } from "@repo/ui";

import { ClassChecklist } from "@/routes/_components/forms/fields/class-checklist";
import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { NameAndDatesFields } from "@/routes/_components/forms/fields/name-and-dates-fields";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { createExams } from "../_lib/exams-api";
import { SCALE_LABELS } from "../_lib/format";
import type { ExamDetail, ScaleId } from "../_lib/types";
import type { SchoolClass } from "@/lib/directory/classes";

const SCALE_OPTIONS = (Object.keys(SCALE_LABELS) as ScaleId[]).map((value) => ({
  value,
  label: SCALE_LABELS[value],
}));

/**
 * A form for new exams, in the panel: a name and the groups sitting it. Each group gets its own
 * exam, with a paper for each subject it is taught on the timetable; the subjects can be changed
 * on the exam.
 */
export function NewExamPanel({
  classes,
  initialClassId,
  onCreated,
  onClose,
}: {
  classes: SchoolClass[];
  initialClassId?: string;
  onCreated: (created: ExamDetail[]) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [name, setName] = useState("");
  const [picked, setPicked] = useState<Set<string>>(
    new Set(initialClassId ? [initialClassId] : []),
  );
  const [start, setStart] = useState<string | null>(null);
  const [end, setEnd] = useState<string | null>(null);
  const [maxMarks, setMaxMarks] = useState("100");
  const [scale, setScale] = useState<string | null>(null);
  const { busy, runBusy, error, setError, firstRef } = useFormState();

  const blank = name.trim() === "" || picked.size === 0;

  async function submit() {
    if (blank) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createExams({
            name,
            classIds: [...picked],
            startDate: start,
            endDate: end,
            gradeScale: scale ?? undefined,
            // Sent as typed: the server says if it is not a whole number, rather than guessing 100.
            maxMarks: maxMarks.trim() === "" ? undefined : maxMarks,
          }),
        );
      } catch (failure) {
        setError(
          failure instanceof Error
            ? failure.message
            : `The ${lower(terms.exam.one)} could not be set up.`,
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={`New ${lower(terms.exam.one)}`}
      submitLabel={
        picked.size > 1
          ? `Set up ${picked.size} ${lower(terms.exam.many)}`
          : `Set up ${lower(terms.exam.one)}`
      }
      busy={busy}
      submitDisabled={blank}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <NameAndDatesFields
          nameLabel={`${terms.exam.one} name`}
          namePlaceholder={terms.examExample}
          maxLength={80}
          name={name}
          onName={setName}
          start={start}
          onStart={setStart}
          end={end}
          onEnd={setEnd}
          firstRef={firstRef}
        />
        <Form.Item field="exam-maxMarks" label={`Marks for each ${lower(terms.subject.one)}`}>
          <Input
            inputMode="numeric"
            aria-label={`Marks for each ${lower(terms.subject.one)}`}
            value={maxMarks}
            onValueChange={setMaxMarks}
          />
        </Form.Item>
        <Form.Item field="exam-scale" label="Grading">
          <OptionSelect
            label="Grading"
            value={scale}
            noneLabel="The usual for this place"
            options={SCALE_OPTIONS}
            onChange={setScale}
          />
        </Form.Item>
      </div>

      <DetailSection title={terms.group.many} count={picked.size}>
        {classes.length === 0 ? (
          <div className={"slatepencil-px_3"}>
            <Text color="tertiary">Add {lower(terms.group.many)} first.</Text>
          </div>
        ) : (
          <ClassChecklist
            classes={classes}
            picked={picked}
            onChange={(next) => {
              setPicked(next);
              setError(null);
            }}
          />
        )}
      </DetailSection>
    </FormPanel>
  );
}
