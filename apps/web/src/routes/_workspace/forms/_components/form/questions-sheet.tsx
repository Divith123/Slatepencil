import { useState, type ReactNode } from "react";

import { FORM_LIMITS, QUESTION_TYPES, type FormInput, type QuestionType } from "@/lib/domain/forms";
import { Button, IconPlus, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import {
  addQuestion,
  changeQuestion,
  moveQuestion,
  removeQuestion,
  retype,
} from "../../_lib/draft";
import { QuestionCard } from "./question-card";

const TYPES = QUESTION_TYPES.map((one) => ({ value: one.id, label: one.label }));

/**
 * The questions of a form, as cards in the order they are asked. The changes belong to the draft the
 * page holds, and are kept only when the page saves them.
 */
export function QuestionsSheet({
  draft,
  lockedIds,
  problems,
  heading,
  onChange,
}: {
  draft: FormInput;
  /** Questions that went out, whose kind of answer can no longer change. */
  lockedIds: readonly string[];
  /** What still stands between the form and sending it. */
  problems: readonly string[];
  heading: ReactNode;
  onChange: (questions: FormInput["questions"]) => void;
}) {
  const [adding, setAdding] = useState<QuestionType>("text");
  const { questions } = draft;

  return (
    <>
      {heading}
      {draft.kind === "consent" ? (
        <Text color="secondary">
          A consent form needs no questions. Add one only to ask something with it, such as which
          trips the permission covers. It is asked only of those who agree.
        </Text>
      ) : null}
      {questions.length === 0 ? (
        <Text color="secondary">No questions yet. Add the first below.</Text>
      ) : (
        questions.map((question, index) => (
          <QuestionCard
            key={question.id}
            question={question}
            number={index + 1}
            last={index === questions.length - 1}
            locked={lockedIds.includes(question.id)}
            onChange={(patch) => onChange(changeQuestion(questions, question.id, patch))}
            onRetype={(type) =>
              onChange(questions.map((one) => (one.id === question.id ? retype(one, type) : one)))
            }
            onMove={(by) => onChange(moveQuestion(questions, question.id, by))}
            onRemove={() => onChange(removeQuestion(questions, question.id))}
          />
        ))
      )}
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <div className={"slatepencil-w_200px"}>
          <OptionSelect
            label="Kind of answer for the new question"
            value={adding}
            options={TYPES}
            onChange={(next) => next && setAdding(next as QuestionType)}
          />
        </div>
        <Button
          variant="outline"
          disabled={questions.length >= FORM_LIMITS.questions}
          startIcon={<IconPlus size="var(--t-icon-size-md)" />}
          onClick={() => onChange(addQuestion(questions, adding))}
        >
          Add a question
        </Button>
        <Text color="tertiary">{`${questions.length} of ${FORM_LIMITS.questions}`}</Text>
      </div>
      {problems.length > 0 ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Text weight="medium">Before it can be sent</Text>
          <ul className={"slatepencil-m_0 slatepencil-ps_5"}>
            {problems.map((problem) => (
              <li key={problem}>
                <Text color="secondary">{problem}</Text>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </>
  );
}
