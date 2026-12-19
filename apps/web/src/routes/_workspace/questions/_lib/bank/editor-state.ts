import {
  QUESTION_LIMITS,
  normalizeTags,
  questionProblems,
  type Difficulty,
  type QuestionFields,
  type QuestionVersionDto,
} from "@/lib/domain/questions";

/** A choice as it is edited: `key` names it on screen, `id` is the one the server gave it. */
export interface EditableChoice {
  key: string;
  id?: string;
  text: string;
  correct: boolean;
}

export interface EditableFields {
  stem: string;
  explanation: string;
  difficulty: Difficulty;
  tags: string[];
  marks: number;
  options: EditableChoice[];
}

const blankChoice = (index: number): EditableChoice => ({
  key: `blank-${index}`,
  text: "",
  correct: false,
});

/** A question not yet written: two empty choices, none marked. */
export const blankFields = (): EditableFields => ({
  stem: "",
  explanation: "",
  difficulty: "medium",
  tags: [],
  marks: 1,
  options: [blankChoice(0), blankChoice(1)],
});

/** The fields of a version, ready to edit; choices keep their ids so they stay the same choices. */
export const fieldsFromVersion = (version: QuestionVersionDto): EditableFields => ({
  stem: version.stem,
  explanation: version.explanation,
  difficulty: version.difficulty,
  tags: [...version.tags],
  marks: version.marks,
  options:
    version.options.length > 0
      ? version.options.map((option) => ({
          key: option.id,
          id: option.id,
          text: option.text,
          correct: option.correct === true,
        }))
      : blankFields().options,
});

/** What the server is sent. A choice that was never saved has no id yet. */
export const toInput = (fields: EditableFields): QuestionFields => ({
  stem: fields.stem,
  explanation: fields.explanation,
  difficulty: fields.difficulty,
  tags: fields.tags,
  marks: fields.marks,
  options: fields.options.map((option) => ({
    ...(option.id === undefined ? {} : { id: option.id }),
    text: option.text,
    correct: option.correct,
  })),
});

/** What is wrong with the question, in words; empty when it may be sent for review. */
export const problemsOf = (fields: EditableFields): string[] => questionProblems(toInput(fields));

/** Whether two sets of fields say the same thing, so a save would change nothing. */
export function sameFields(a: EditableFields, b: EditableFields): boolean {
  if (
    a.stem !== b.stem ||
    a.explanation !== b.explanation ||
    a.difficulty !== b.difficulty ||
    a.marks !== b.marks
  )
    return false;
  const tagsA = normalizeTags(a.tags);
  const tagsB = normalizeTags(b.tags);
  if (tagsA.length !== tagsB.length || tagsA.some((tag, index) => tag !== tagsB[index]))
    return false;
  return (
    a.options.length === b.options.length &&
    a.options.every((option, index) => {
      const other = b.options[index]!;
      return (
        option.id === other.id && option.text === other.text && option.correct === other.correct
      );
    })
  );
}

/** Marks one choice as the right one and every other as not. */
export const markCorrect = (fields: EditableFields, key: string): EditableFields => ({
  ...fields,
  options: fields.options.map((option) => ({ ...option, correct: option.key === key })),
});

export const canAddChoice = (fields: EditableFields): boolean =>
  fields.options.length < QUESTION_LIMITS.maxOptions;

export const canRemoveChoice = (fields: EditableFields): boolean =>
  fields.options.length > QUESTION_LIMITS.minOptions;

/** The next key for a choice added on screen: one more than the highest used so far. */
const nextKey = (fields: EditableFields): string => {
  const used = fields.options.map((option) => Number(/^added-(\d+)$/.exec(option.key)?.[1] ?? 0));
  return `added-${Math.max(0, ...used) + 1}`;
};

export const addChoice = (fields: EditableFields): EditableFields =>
  canAddChoice(fields)
    ? {
        ...fields,
        options: [...fields.options, { key: nextKey(fields), text: "", correct: false }],
      }
    : fields;

export const removeChoice = (fields: EditableFields, key: string): EditableFields =>
  canRemoveChoice(fields)
    ? { ...fields, options: fields.options.filter((option) => option.key !== key) }
    : fields;

/** Adds the tag the person typed, as the server will keep it, unless it is empty, a repeat or one too many. */
export function addTag(fields: EditableFields, typed: string): EditableFields {
  const next = normalizeTags([...fields.tags, typed.slice(0, QUESTION_LIMITS.tag)]);
  return next.length > QUESTION_LIMITS.tags ? fields : { ...fields, tags: next };
}

export const removeTag = (fields: EditableFields, tag: string): EditableFields => ({
  ...fields,
  tags: fields.tags.filter((one) => one !== tag),
});
