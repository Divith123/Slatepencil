import { useState } from "react";

import { QUESTION_LIMITS, type QuestionDetailDto } from "@/lib/domain/questions";
import { Field, Text, Textarea } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { blankFields, toInput } from "../../_lib/bank/editor-state";
import { createQuestion } from "../../_lib/bank/questions-api";
import type { SubjectChoice } from "../../_lib/types";
import { SubjectSelect, useChosenSubject } from "../subject-controls";

/**
 * Starts a question as a draft: where it belongs and what it asks. The choices, the level and
 * the tags are written on the page of the question, where it can be saved as often as needed
 * before it is sent for review.
 */
export function NewQuestionPanel({
  subjects,
  initialSubjectId,
  onCreated,
  onClose,
}: {
  subjects: readonly SubjectChoice[];
  initialSubjectId?: string;
  onCreated: (question: QuestionDetailDto) => void;
  onClose: () => void;
}) {
  const [subjectId, setSubjectId] = useChosenSubject(subjects, initialSubjectId);
  const [stem, setStem] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    if (subjectId === null) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createQuestion(subjectId, toInput({ ...blankFields(), stem })));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The question could not be started.");
      }
    });
  }

  return (
    <FormPanel
      title="New question"
      submitLabel="Start question"
      busy={busy}
      submitDisabled={subjectId === null}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <SubjectSelect subjects={subjects} value={subjectId} onChange={setSubjectId} />
        <Field.Root>
          <Field.Label htmlFor="new-question-stem">Question</Field.Label>
          <Textarea
            id="new-question-stem"
            resize="auto"
            maxRows={8}
            maxLength={QUESTION_LIMITS.stem}
            value={stem}
            onValueChange={setStem}
          />
        </Field.Root>
        <Text color="tertiary">
          It starts as a draft that only you, or those who oversee the question bank, can change.
          You add the choices and send it for review on the next page.
        </Text>
      </div>
    </FormPanel>
  );
}
