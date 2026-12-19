import { FORM_LIMITS, type FormInput, type FormQuestion, type QuestionType } from "./forms.js";

const DAY = /^\d{4}-\d{2}-\d{2}$/;
const ID = /^[a-z0-9]{3,16}$/;
const TYPES: ReadonlySet<QuestionType> = new Set([
  "text",
  "longText",
  "number",
  "choice",
  "multi",
  "date",
  "yesNo",
  "rating",
]);
const KINDS: ReadonlySet<string> = new Set(["form", "survey", "poll", "consent"]);

export const hasOptions = (type: QuestionType): boolean => type === "choice" || type === "multi";

/** A question with the blanks a new one starts from. */
export function blankQuestion(id: string, type: QuestionType = "text"): FormQuestion {
  return {
    id,
    type,
    label: "",
    why: "",
    help: "",
    required: false,
    sensitive: false,
    options: hasOptions(type) ? ["", ""] : [],
    min: null,
    max: null,
  };
}

/** Options as they are kept: trimmed, and each once whatever its case. */
export function normalizeOptions(options: readonly string[]): string[] {
  const seen = new Set<string>();
  const kept: string[] = [];
  for (const option of options) {
    const clean = option.trim().replace(/\s+/g, " ");
    const key = clean.toLowerCase();
    if (clean === "" || seen.has(key)) continue;
    seen.add(key);
    kept.push(clean);
  }
  return kept;
}

/** A question as it is stored: trimmed, with only the parts its type uses. */
export function normalizeQuestion(question: FormQuestion): FormQuestion {
  const type = question.type;
  return {
    id: question.id,
    type,
    label: question.label.trim(),
    why: question.why.trim(),
    help: question.help.trim(),
    required: question.required === true,
    sensitive: question.sensitive === true,
    options: hasOptions(type) ? normalizeOptions(question.options) : [],
    min: type === "number" ? (question.min ?? null) : null,
    max: type === "number" ? (question.max ?? null) : null,
  };
}

const tooLong = (what: string, limit: number) => `Keep ${what} under ${limit} characters.`;

/** What is wrong with a form's settings and questions, in words; empty when it may be saved as a draft. */
export function formProblems(input: FormInput): string[] {
  const problems: string[] = [];
  const name = input.name.trim();
  if (name === "") problems.push("Give the form a name.");
  if (name.length > FORM_LIMITS.name) problems.push(tooLong("the name", FORM_LIMITS.name));
  if (input.description.length > FORM_LIMITS.description)
    problems.push(tooLong("the description", FORM_LIMITS.description));
  if (input.purpose.length > FORM_LIMITS.purpose)
    problems.push(tooLong("what it is for", FORM_LIMITS.purpose));
  if (input.consentText.length > FORM_LIMITS.consentText)
    problems.push(tooLong("the consent text", FORM_LIMITS.consentText));
  if (!KINDS.has(input.kind)) problems.push("Choose what kind of form this is.");
  if (
    !Number.isInteger(input.retentionDays) ||
    input.retentionDays < 1 ||
    input.retentionDays > FORM_LIMITS.retentionMax
  )
    problems.push(`Keep answers for between 1 and ${FORM_LIMITS.retentionMax} days.`);
  if (input.closesOn !== null && !DAY.test(input.closesOn))
    problems.push("Choose the last day it takes answers, or leave it empty.");
  if (!input.allClasses && input.classIds.length === 0)
    problems.push("Choose who it is for, or send it to everyone.");
  if (input.classIds.length > FORM_LIMITS.classes)
    problems.push(`Choose at most ${FORM_LIMITS.classes} groups.`);
  if (input.reviewerIds.length > FORM_LIMITS.reviewers)
    problems.push(`Name at most ${FORM_LIMITS.reviewers} people who read the answers.`);
  if (input.anonymous && input.kind === "consent")
    problems.push("A consent form has to say who agreed, so it cannot be anonymous.");

  if (input.questions.length > FORM_LIMITS.questions)
    problems.push(`Ask at most ${FORM_LIMITS.questions} questions.`);
  const seen = new Set<string>();
  input.questions.forEach((question, index) => {
    const at = `Question ${index + 1}`;
    if (!ID.test(question.id) || seen.has(question.id))
      problems.push(`${at} has no valid identity.`);
    seen.add(question.id);
    if (!TYPES.has(question.type)) problems.push(`${at} has an unknown type.`);
    if (question.label.length > FORM_LIMITS.label)
      problems.push(`${at}: ${tooLong("the question", FORM_LIMITS.label)}`);
    if (question.why.length > FORM_LIMITS.why)
      problems.push(`${at}: ${tooLong("the reason", FORM_LIMITS.why)}`);
    if (question.help.length > FORM_LIMITS.help)
      problems.push(`${at}: ${tooLong("the hint", FORM_LIMITS.help)}`);
    if (hasOptions(question.type)) {
      if (question.options.length > FORM_LIMITS.options)
        problems.push(`${at}: offer at most ${FORM_LIMITS.options} choices.`);
      if (question.options.some((option) => option.length > FORM_LIMITS.option))
        problems.push(`${at}: ${tooLong("a choice", FORM_LIMITS.option)}`);
    }
    if (
      question.type === "number" &&
      question.min !== null &&
      question.max !== null &&
      question.min > question.max
    )
      problems.push(`${at}: the lowest number is above the highest.`);
  });
  return problems;
}

/**
 * What stands between a form and its recipients: everything `formProblems` allows in a draft but a
 * form cannot go out with. A form that collects must say what for and why each question is asked,
 * and anything sensitive needs the respondent's consent.
 */
export function publishProblems(input: FormInput): string[] {
  const problems = formProblems(input);
  if (problems.length > 0) return problems;

  const consentLength = input.consentText.trim().length;
  if (input.purpose.trim().length < FORM_LIMITS.purposeMin)
    problems.push("Say what the answers are collected for.");
  if (input.kind === "consent") {
    if (consentLength < FORM_LIMITS.purposeMin)
      problems.push("Write what the respondent is agreeing to.");
  } else if (input.questions.length === 0) {
    problems.push("Ask at least one question.");
  }
  if (input.kind === "poll" && input.questions.length !== 1)
    problems.push("A poll asks exactly one question.");
  if (input.kind === "poll" && consentLength > 0)
    problems.push("A poll takes no consent text. Use a consent form to ask permission.");

  input.questions.forEach((question, index) => {
    const at = `Question ${index + 1}`;
    if (question.label.trim() === "") problems.push(`${at} needs the question itself.`);
    if (question.why.trim().length < FORM_LIMITS.whyMin)
      problems.push(`${at} needs the reason it is asked.`);
    if (hasOptions(question.type) && normalizeOptions(question.options).length < 2)
      problems.push(`${at} needs at least two choices.`);
    if (question.sensitive && consentLength < FORM_LIMITS.purposeMin)
      problems.push(`${at} is sensitive, so the form needs consent text.`);
  });
  if (input.kind === "poll" && input.questions[0]?.required === false)
    problems.push("The question of a poll has to be required.");
  return problems;
}

/** Whether a form takes the respondent's consent: it is a consent form, or it has a consent text. */
export const asksConsent = (form: Pick<FormInput, "kind" | "consentText">): boolean =>
  form.kind === "consent" || form.consentText.trim() !== "";

/** `1 year`, `90 days`: how long answers are kept, in words. */
export function describeRetention(days: number): string {
  if (days % 365 === 0) return days === 365 ? "1 year" : `${days / 365} years`;
  return days === 1 ? "1 day" : `${days} days`;
}
