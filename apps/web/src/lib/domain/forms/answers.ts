import { isDay } from "../calendar/calendar.js";
import {
  FORM_LIMITS,
  type Answer,
  type Answers,
  type ConsentDecision,
  type FormQuestion,
  type QuestionSummaryDto,
  type RecipientState,
} from "./forms.js";

const SAMPLES = 5;

export interface AnswerProblem {
  /** The question it is about; null when it is about the answers as a whole. */
  id: string | null;
  message: string;
}

const isBlank = (value: unknown): boolean =>
  value === undefined ||
  value === null ||
  (typeof value === "string" && value.trim() === "") ||
  (Array.isArray(value) && value.length === 0);

function numberProblem(question: FormQuestion, value: unknown): string | null {
  if (typeof value !== "number" || !Number.isFinite(value)) return "Enter a number.";
  const { min, max } = question;
  if (min !== null && max !== null && (value < min || value > max))
    return `Enter a number from ${min} to ${max}.`;
  if (min !== null && value < min) return `Enter a number of ${min} or more.`;
  if (max !== null && value > max) return `Enter a number of ${max} or less.`;
  return null;
}

/** What is wrong with one answer; null when it is fit to keep. Blank answers are not checked here. */
function problemWith(question: FormQuestion, value: unknown): string | null {
  switch (question.type) {
    case "text":
    case "longText": {
      const limit = question.type === "text" ? FORM_LIMITS.shortAnswer : FORM_LIMITS.longAnswer;
      if (typeof value !== "string") return "Write an answer.";
      return value.trim().length > limit ? `Keep it under ${limit} characters.` : null;
    }
    case "number":
      return numberProblem(question, value);
    case "choice":
      return typeof value === "string" && question.options.includes(value)
        ? null
        : "Choose one of the choices.";
    case "multi":
      return Array.isArray(value) &&
        value.every((one) => typeof one === "string" && question.options.includes(one)) &&
        new Set(value).size === value.length
        ? null
        : "Choose from the choices listed.";
    case "date":
      return typeof value === "string" && isDay(value) ? null : "Choose a date.";
    case "yesNo":
      return typeof value === "boolean" ? null : "Answer yes or no.";
    case "rating":
      return Number.isInteger(value) &&
        (value as number) >= 1 &&
        (value as number) <= FORM_LIMITS.ratingMax
        ? null
        : `Choose a rating from 1 to ${FORM_LIMITS.ratingMax}.`;
  }
}

/**
 * What is wrong with a set of answers to these questions, in words; empty when they may be kept.
 * An answer to a question the form does not ask is refused, so a form never collects more than it
 * said it would.
 */
export function answerProblems(
  questions: readonly FormQuestion[],
  answers: unknown,
): AnswerProblem[] {
  if (typeof answers !== "object" || answers === null || Array.isArray(answers))
    return [{ id: null, message: "Send the answers as a list." }];
  const given = answers as Record<string, unknown>;
  const problems: AnswerProblem[] = [];

  const known = new Set(questions.map((question) => question.id));
  if (Object.keys(given).some((id) => !known.has(id)))
    problems.push({
      id: null,
      message: "An answer came in for a question this form does not ask.",
    });

  for (const question of questions) {
    const value = given[question.id];
    if (isBlank(value)) {
      if (question.required) problems.push({ id: question.id, message: "Answer this one." });
      continue;
    }
    const message = problemWith(question, value);
    if (message !== null) problems.push({ id: question.id, message });
  }
  return problems;
}

/** The answers as they are kept: only the questions asked, blanks left out, text trimmed. */
export function cleanAnswers(questions: readonly FormQuestion[], answers: Answers): Answers {
  const kept: Answers = {};
  for (const question of questions) {
    const value = answers[question.id];
    if (isBlank(value)) continue;
    kept[question.id] = typeof value === "string" ? value.trim() : (value as Answer);
  }
  return kept;
}

/** An answer in words, for a table cell or a spreadsheet column. */
export function answerText(
  question: Pick<FormQuestion, "type">,
  value: Answer | undefined,
): string {
  if (value === undefined) return "";
  if (question.type === "yesNo") return value === true ? "Yes" : value === false ? "No" : "";
  if (Array.isArray(value)) return value.join("; ");
  return String(value);
}

/** Totals for each question over these answers, the newest first. */
export function summarise(
  questions: readonly FormQuestion[],
  responses: readonly Answers[],
): QuestionSummaryDto[] {
  return questions.map((question) => {
    const values = responses
      .map((answers) => answers[question.id])
      .filter((value): value is Answer => !isBlank(value));
    const counts = new Map<string, number>();
    const options =
      question.type === "yesNo"
        ? ["Yes", "No"]
        : question.type === "rating"
          ? Array.from({ length: FORM_LIMITS.ratingMax }, (_, index) => String(index + 1))
          : question.options;
    for (const option of options) counts.set(option, 0);
    const counted = ["choice", "multi", "yesNo", "rating"].includes(question.type);
    if (counted) {
      for (const value of values) {
        const picked =
          question.type === "yesNo"
            ? [value === true ? "Yes" : "No"]
            : Array.isArray(value)
              ? value
              : [String(value)];
        for (const option of picked) counts.set(option, (counts.get(option) ?? 0) + 1);
      }
    }
    const numbers = values.filter((value): value is number => typeof value === "number");
    return {
      id: question.id,
      label: question.label,
      type: question.type,
      answered: values.length,
      choices: counted ? [...counts].map(([option, count]) => ({ option, count })) : [],
      average:
        (question.type === "number" || question.type === "rating") && numbers.length > 0
          ? Math.round((numbers.reduce((sum, value) => sum + value, 0) / numbers.length) * 100) /
            100
          : null,
      samples:
        question.type === "text" || question.type === "longText"
          ? values.slice(0, SAMPLES).map(String)
          : [],
    };
  });
}

/**
 * Where one recipient stands. A response from before the consent text last changed no longer
 * counts: it has to be renewed. Erased answers leave the fact that they were given, and an
 * anonymous form never kept a link back to say more.
 */
export function recipientState(input: {
  asksConsent: boolean;
  anonymous: boolean;
  /** The first version that carries the consent text as it reads now. */
  consentVersion: number;
  responded: boolean;
  response: { version: number; consent: ConsentDecision | null } | null;
}): RecipientState {
  const { response } = input;
  if (response === null) {
    if (!input.responded) return "waiting";
    return input.anonymous ? "answered" : "erased";
  }
  if (!input.asksConsent) return "answered";
  if (response.consent === "withdrawn") return "withdrawn";
  if (response.consent === "declined") return "declined";
  if (response.consent === null || response.version < input.consentVersion) return "renew";
  return "given";
}
