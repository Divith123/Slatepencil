import {
  blankQuestion,
  hasOptions,
  type FormDetailDto,
  type FormInput,
  type FormQuestion,
  type QuestionType,
} from "@/lib/domain/forms";

/** A form as it is being written: every setting and question, before it is saved. */
export const draftOf = (form: FormDetailDto): FormInput => ({
  name: form.name,
  description: form.description,
  kind: form.kind,
  purpose: form.purpose,
  anonymous: form.anonymous,
  allowChange: form.allowChange,
  consentText: form.consentText,
  retentionDays: form.retentionDays,
  closesOn: form.closesOn,
  allClasses: form.allClasses,
  classIds: form.classes.map((one) => one.id),
  reviewerIds: form.reviewers.map((one) => one.id),
  questions: form.questions,
});

export const sameDraft = (a: FormInput, b: FormInput): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

/** An identity for a new question: lower case letters and digits, which the server accepts. */
export const newQuestionId = (): string => crypto.randomUUID().replaceAll("-", "").slice(0, 10);

export const addQuestion = (
  questions: readonly FormQuestion[],
  type: QuestionType = "text",
): FormQuestion[] => [...questions, blankQuestion(newQuestionId(), type)];

export const changeQuestion = (
  questions: readonly FormQuestion[],
  id: string,
  patch: Partial<FormQuestion>,
): FormQuestion[] => questions.map((one) => (one.id === id ? { ...one, ...patch } : one));

/** A question as another type: what the old type kept that the new one has no use for is dropped. */
export function retype(question: FormQuestion, type: QuestionType): FormQuestion {
  return {
    ...question,
    type,
    options: hasOptions(type) ? (question.options.length >= 2 ? question.options : ["", ""]) : [],
    min: type === "number" ? question.min : null,
    max: type === "number" ? question.max : null,
  };
}

export const removeQuestion = (questions: readonly FormQuestion[], id: string): FormQuestion[] =>
  questions.filter((one) => one.id !== id);

/** Moves a question up (`-1`) or down (`1`) one place; at an end it stays. */
export function moveQuestion(
  questions: readonly FormQuestion[],
  id: string,
  by: -1 | 1,
): FormQuestion[] {
  const from = questions.findIndex((one) => one.id === id);
  const to = from + by;
  if (from < 0 || to < 0 || to >= questions.length) return [...questions];
  const next = [...questions];
  const [moved] = next.splice(from, 1);
  next.splice(to, 0, moved!);
  return next;
}
