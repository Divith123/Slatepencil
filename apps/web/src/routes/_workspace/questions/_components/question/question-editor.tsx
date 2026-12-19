import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import { QUESTION_LIMITS, type QuestionDetailDto } from "@/lib/domain/questions";
import {
  Button,
  Field,
  IconPlus,
  IconTrash,
  Input,
  LightIconButton,
  NumberStepper,
  Radio,
  SegmentedControl,
  Text,
  Textarea,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  addChoice,
  addTag,
  canAddChoice,
  canRemoveChoice,
  fieldsFromVersion,
  markCorrect,
  problemsOf,
  removeChoice,
  removeTag,
  sameFields,
  toInput,
  type EditableFields,
} from "../../_lib/bank/editor-state";
import { DIFFICULTY_LABELS, choiceLetter } from "../../_lib/format";
import {
  discardDraft,
  fetchQuestion,
  saveDraft,
  submitQuestion,
} from "../../_lib/bank/questions-api";
import { EditorFrame } from "@/routes/_components/forms/frames/editor-frame";
import { TagField } from "./tag-field";

const LEVELS = (["easy", "medium", "hard"] as const).map((value) => ({
  value,
  label: DIFFICULTY_LABELS[value],
}));

/**
 * The question being written. It is saved whole as the draft, so it may be unfinished; sending it
 * for review checks it in full, and the list of what is still missing stays in view. Saving a
 * question that has no draft yet starts its next version.
 */
export function QuestionEditor({
  question,
  start,
  hasDraft,
  onChanged,
  onCancel,
}: {
  question: QuestionDetailDto;
  /** What the editor opens with: the draft, or the version in force when a new one is being started. */
  start: EditableFields;
  /** Whether the start is a draft that was saved, as opposed to the beginning of a new version. */
  hasDraft: boolean;
  onChanged: (next: QuestionDetailDto) => void;
  /** Leaves a new version that was never saved. */
  onCancel: () => void;
}) {
  const router = useRouter();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [fields, setFields] = useState(start);
  const [saved, setSaved] = useState(start);
  const [drafted, setDrafted] = useState(hasDraft);
  const [discarding, setDiscarding] = useState(false);
  const problems = useMemo(() => problemsOf(fields), [fields]);
  const dirty = !sameFields(fields, saved);
  const rightKey = fields.options.find((option) => option.correct)?.key ?? "";

  const patch = (change: Partial<EditableFields>) =>
    setFields((current) => ({ ...current, ...change }));

  function adopt(next: QuestionDetailDto) {
    const open = next.versions.find((one) => one.status === "draft" || one.status === "in-review");
    if (open) {
      const adopted = fieldsFromVersion(open);
      setFields(adopted);
      setSaved(adopted);
      setDrafted(true);
    }
    onChanged(next);
  }

  async function save(): Promise<QuestionDetailDto | null> {
    try {
      const next = await saveDraft(question.id, toInput(fields));
      adopt(next);
      return next;
    } catch (failure) {
      fail(failure);
      return null;
    }
  }

  const saveOnly = () => runBusy(async () => void (await save()));

  const send = () =>
    runBusy(async () => {
      if (dirty || !drafted) {
        if ((await save()) === null) return;
      }
      try {
        adopt(await submitQuestion(question.id));
      } catch (failure) {
        fail(failure);
      }
    });

  const discard = () =>
    runBusy(async () => {
      try {
        const { removed } = await discardDraft(question.id);
        setDiscarding(false);
        if (removed) {
          router.push("/questions");
          return;
        }
        onChanged(await fetchQuestion(question.id));
        onCancel();
      } catch (failure) {
        setDiscarding(false);
        fail(failure);
      }
    });

  return (
    <>
      <EditorFrame
        status={dirty ? "Changes not saved" : drafted ? "Saved as a draft" : "Nothing written yet"}
        onSubmit={() => {
          if (!busy && dirty) void saveOnly();
        }}
        actions={
          <>
            {drafted ? (
              <Button
                variant="ghost"
                color="danger"
                disabled={busy}
                onClick={() => setDiscarding(true)}
              >
                Discard draft
              </Button>
            ) : (
              <Button variant="ghost" disabled={busy} onClick={onCancel}>
                Cancel
              </Button>
            )}
            <Button
              variant="outline"
              loading={busy}
              disabled={!dirty}
              onClick={() => void saveOnly()}
            >
              Save draft
            </Button>
            <Button
              variant="solid"
              color="accent"
              loading={busy}
              disabled={problems.length > 0 || (!drafted && !dirty)}
              onClick={() => void send()}
            >
              Send for review
            </Button>
          </>
        }
      >
        <Field.Root>
          <Field.Label htmlFor="question-stem">Question</Field.Label>
          <Textarea
            id="question-stem"
            resize="auto"
            maxRows={10}
            maxLength={QUESTION_LIMITS.stem}
            value={fields.stem}
            onValueChange={(stem) => patch({ stem })}
          />
        </Field.Root>

        <fieldset
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"
          }
        >
          <Text render={<legend />} weight="medium">
            Choices
          </Text>
          <Text color="tertiary">
            Pick the right answer with the round button. Give between 2 and 6 choices.
          </Text>
          <Radio.Group
            aria-label="The right answer"
            value={rightKey}
            onValueChange={(key) => setFields((current) => markCorrect(current, String(key)))}
            className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
          >
            {fields.options.map((option, index) => (
              <div
                key={option.key}
                className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
              >
                <Radio
                  value={option.key}
                  aria-label={`Choice ${choiceLetter(index)} is the right answer`}
                />
                <Text color="tertiary" weight="medium" className={"slatepencil-w_4"}>
                  {choiceLetter(index)}
                </Text>
                <Input
                  aria-label={`Choice ${choiceLetter(index)}`}
                  value={option.text}
                  maxLength={QUESTION_LIMITS.option}
                  autoComplete="off"
                  className={"slatepencil-flex_1"}
                  onValueChange={(text) =>
                    patch({
                      options: fields.options.map((one) =>
                        one.key === option.key ? { ...one, text } : one,
                      ),
                    })
                  }
                />
                <LightIconButton
                  aria-label={`Remove choice ${choiceLetter(index)}`}
                  tooltip="Remove choice"
                  disabled={!canRemoveChoice(fields)}
                  onClick={() => setFields((current) => removeChoice(current, option.key))}
                >
                  <IconTrash />
                </LightIconButton>
              </div>
            ))}
          </Radio.Group>
          <div>
            <Button
              variant="ghost"
              disabled={!canAddChoice(fields)}
              startIcon={<IconPlus size="var(--t-icon-size-md)" />}
              onClick={() => setFields((current) => addChoice(current))}
            >
              Add a choice
            </Button>
          </div>
        </fieldset>

        <Field.Root>
          <Field.Label htmlFor="question-explanation">Explanation</Field.Label>
          <Textarea
            id="question-explanation"
            resize="auto"
            maxRows={8}
            maxLength={QUESTION_LIMITS.explanation}
            placeholder="Why the answer is right, for whoever reviews it"
            value={fields.explanation}
            onValueChange={(explanation) => patch({ explanation })}
          />
        </Field.Root>

        <div
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_flex-end slatepencil-gap_5"
          }
        >
          <Field.Root>
            <Field.Label nativeLabel={false} render={<span id="question-level-label" />}>
              Level
            </Field.Label>
            <SegmentedControl
              aria-labelledby="question-level-label"
              value={fields.difficulty}
              onValueChange={(difficulty) => patch({ difficulty })}
              options={LEVELS}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="question-marks">Marks</Field.Label>
            <NumberStepper
              id="question-marks"
              min={1}
              max={QUESTION_LIMITS.maxMarks}
              step={1}
              value={fields.marks}
              onValueChange={(next) => patch({ marks: Math.round(next ?? 1) })}
            />
          </Field.Root>
        </div>

        <Field.Root>
          <Field.Label htmlFor="question-tags">Tags</Field.Label>
          <TagField
            id="question-tags"
            tags={fields.tags}
            onAdd={(tag) => setFields((current) => addTag(current, tag))}
            onRemove={(tag) => setFields((current) => removeTag(current, tag))}
          />
        </Field.Root>

        {problems.length > 0 ? (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
            <Text weight="medium">Before it can be sent for review</Text>
            <ul className={"slatepencil-m_0 slatepencil-ps_5"}>
              {problems.map((problem) => (
                <li key={problem}>
                  <Text color="secondary">{problem}</Text>
                </li>
              ))}
            </ul>
          </div>
        ) : null}
      </EditorFrame>

      <ConfirmDialog
        open={discarding}
        title="Discard this draft?"
        body={
          question.versions.length === 1
            ? "The question was never approved, so it goes with its draft."
            : `Version ${question.approvedVersion ?? ""} stays in force.`
        }
        confirmLabel="Discard"
        tone="danger"
        busy={busy}
        onCancel={() => setDiscarding(false)}
        onConfirm={() => void discard()}
      />
    </>
  );
}
