import { useState } from "react";

import { DatePicker, Input, Textarea, Form } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { createHomework } from "../_lib/homework-api";
import type { HomeworkDetail, SubjectChoice } from "../_lib/types";
import type { SchoolClass } from "@/lib/directory/classes";

/**
 * A form for one new assignment: the group it is for — a whole class or one of its sections — the
 * subject it is in, a title, what to do and the day it is due. Whoever teaches that subject to
 * that group, or oversees homework, may set it; the server decides that, not this form.
 */
export function NewHomeworkPanel({
  classes,
  subjects,
  initialClassId,
  onCreated,
  onClose,
}: {
  classes: SchoolClass[];
  subjects: SubjectChoice[];
  initialClassId?: string;
  onCreated: (created: HomeworkDetail) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const terms = useTerms();
  const [classId, setClassId] = useState(initialClassId ?? "");
  const [sectionId, setSectionId] = useState<string | null>(null);
  const [subjectId, setSubjectId] = useState("");
  const [title, setTitle] = useState("");
  const [instructions, setInstructions] = useState("");
  const [dueOn, setDueOn] = useState<string | null>(null);
  const { busy, runBusy, error, setError, firstRef } = useFormState();

  const picked = classes.find((item) => item.id === classId);
  const blank = classId === "" || subjectId === "" || title.trim() === "" || dueOn === null;

  async function submit() {
    if (blank) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createHomework({
            classId,
            sectionId,
            subjectId,
            title,
            instructions,
            dueOn: dueOn as string,
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The assignment could not be set.");
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title="New assignment"
      submitLabel="Set the work"
      busy={busy}
      submitDisabled={blank}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="homework-classId" label={terms.group.one}>
          <OptionSelect
            label={terms.group.one}
            value={classId}
            placeholder={`Choose a ${lower(terms.group.one)}`}
            options={classes.map((item) => ({ value: item.id, label: item.name }))}
            onChange={(next) => {
              setClassId(next ?? "");
              setSectionId(null);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="homework-sectionId" label={terms.section.one}>
          <OptionSelect
            label={terms.section.one}
            value={sectionId}
            noneLabel={`The whole ${lower(terms.group.one)}`}
            options={(picked?.sections ?? []).map((section) => ({
              value: section.id,
              label: section.name,
            }))}
            onChange={(next) => setSectionId(next ?? null)}
          />
        </Form.Item>
        <Form.Item field="homework-subjectId" label={terms.subject.one}>
          <OptionSelect
            label={terms.subject.one}
            value={subjectId}
            placeholder={`Choose a ${lower(terms.subject.one)}`}
            options={subjects.map((subject) => ({ value: subject.id, label: subject.name }))}
            onChange={(next) => {
              setSubjectId(next ?? "");
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="homework-title" label="Assignment">
          <Input
            ref={firstRef}
            autoComplete="off"
            aria-label="Assignment title"
            placeholder="Fractions worksheet"
            value={title}
            onValueChange={(next) => {
              setTitle(next);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="homework-dueOn" label="Due on">
          <DatePicker
            dateFormat={dateOrder}
            aria-label="Due on"
            placeholder={datePlaceholder}
            value={dueOn}
            onChange={(next) => {
              setDueOn(next);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="homework-instructions" label="What to do">
          <Textarea
            rows={3}
            aria-label="What to do"
            placeholder="Questions 1 to 10."
            value={instructions}
            onValueChange={setInstructions}
          />
        </Form.Item>
      </div>
    </FormPanel>
  );
}
