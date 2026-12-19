/**
 * Forms and surveys (master spec M45): one form engine for feedback, polls, custom data collection
 * and consent. A form collects only what it says it is for, each question says why it is asked,
 * a published form is frozen as a numbered version, and answers are kept for a set time and then
 * erased. The rules here are shared by the API, which enforces them, and the screens, which say
 * what is wrong before a request is sent.
 */

export type FormKind = "form" | "survey" | "poll" | "consent";
export type FormStatus = "draft" | "open" | "closed";
export type QuestionType =
  "text" | "longText" | "number" | "choice" | "multi" | "date" | "yesNo" | "rating";

/** What a respondent decided on a form that asks for consent. */
export type ConsentDecision = "given" | "declined" | "withdrawn";

export const FORM_LIMITS = {
  name: 120,
  description: 1000,
  purpose: 300,
  consentText: 2000,
  questions: 30,
  label: 200,
  why: 200,
  help: 300,
  options: 20,
  option: 100,
  shortAnswer: 300,
  longAnswer: 2000,
  retentionMax: 3650,
  retentionDefault: 365,
  reviewers: 20,
  classes: 100,
  /** The least characters that can say what a form is for, or what a consent covers. */
  purposeMin: 10,
  whyMin: 3,
  ratingMax: 5,
} as const;

export interface FormQuestion {
  /** Stays the same across versions, so answers to it can be followed. */
  id: string;
  type: QuestionType;
  label: string;
  /** Why it is asked; shown to whoever answers. */
  why: string;
  help: string;
  required: boolean;
  /** Health, belief, or anything else that needs the respondent's explicit consent to collect. */
  sensitive: boolean;
  /** For `choice` and `multi`. */
  options: string[];
  /** For `number`. */
  min: number | null;
  max: number | null;
}

export type Answer = string | number | boolean | string[];
export type Answers = Record<string, Answer>;

/** A form as it is written. The rules that make it fit to save are `formProblems`. */
export interface FormInput {
  name: string;
  description: string;
  kind: FormKind;
  /** What the form collects its answers for. */
  purpose: string;
  anonymous: boolean;
  /** Whether a respondent may change their answers while it is open. */
  allowChange: boolean;
  /** What a respondent agrees to; required for consent forms and for sensitive questions. */
  consentText: string;
  /** Days answers are kept after they were last given. */
  retentionDays: number;
  /** The last day it takes answers; null for no end. */
  closesOn: string | null;
  allClasses: boolean;
  classIds: string[];
  reviewerIds: string[];
  questions: FormQuestion[];
}

export interface FormDto {
  id: string;
  name: string;
  description: string;
  kind: FormKind;
  status: FormStatus;
  purpose: string;
  anonymous: boolean;
  allowChange: boolean;
  consentText: string;
  retentionDays: number;
  closesOn: string | null;
  /** The number of the version recipients answer; 0 until it is first published. */
  version: number;
  /** Whether the questions or terms were changed after the last publish. */
  unpublishedChanges: boolean;
  publishedAt: string | null;
  closedAt: string | null;
  questionCount: number;
  allClasses: boolean;
  classes: { id: string; name: string }[];
  createdByName: string;
  recipients: number;
  answered: number;
  /** Whether the viewer may read its responses and change it. */
  canManage: boolean;
  updatedAt: string;
}

export interface FormDetailDto extends FormDto {
  questions: FormQuestion[];
  /** Questions in the version that went out; what they ask for cannot change. */
  lockedQuestionIds: string[];
  reviewers: { id: string; name: string }[];
}

export interface FormCountsDto {
  draft: number;
  open: number;
  closed: number;
  /** Answers waiting to be given, and given, across the forms in force. */
  waiting: number;
  answered: number;
}

export interface FormListDto {
  forms: FormDto[];
  total: number;
  counts: FormCountsDto;
}

/** Where one recipient stands on a form. */
export type RecipientState =
  "waiting" | "answered" | "given" | "declined" | "withdrawn" | "renew" | "erased";

interface PersonRef {
  id: string;
  name: string;
  admissionNumber: string;
  className: string | null;
}

export interface RecipientDto {
  id: string;
  person: PersonRef;
  /** Whether anyone holds an email address to reach them through the portal. */
  reachable: boolean;
  state: RecipientState;
  respondedAt: string | null;
  respondedByName: string;
  /** The version they answered. */
  version: number | null;
}

export interface RecipientCountsDto {
  recipients: number;
  reachable: number;
  unreachable: number;
  waiting: number;
  answered: number;
  given: number;
  declined: number;
  withdrawn: number;
  renew: number;
  erased: number;
}

export interface RecipientListDto {
  recipients: RecipientDto[];
  total: number;
  counts: RecipientCountsDto;
}

interface ResponseDto {
  id: string;
  version: number;
  /** Null on an anonymous form. */
  person: PersonRef | null;
  respondedByName: string;
  submittedAt: string;
  consent: ConsentDecision | null;
  answers: Answers;
  /** When the answers are erased. */
  expiresAt: string;
}

export interface ResponseListDto {
  responses: ResponseDto[];
  total: number;
  /** Every question asked in any version, the latest wording of each. */
  questions: FormQuestion[];
}

export interface QuestionSummaryDto {
  id: string;
  label: string;
  type: QuestionType;
  answered: number;
  /** How many chose each option, for `choice`, `multi` and `yesNo`. */
  choices: { option: string; count: number }[];
  /** For `number` and `rating`. */
  average: number | null;
  /** The newest answers, for `text` and `longText`. */
  samples: string[];
}

export interface FormSummaryDto {
  responses: number;
  questions: QuestionSummaryDto[];
}

/** One form waiting on, or answered for, one of a parent's children. */
export type PortalFormState = RecipientState | "closed";

export interface PortalFormItemDto {
  formId: string;
  personId: string;
  personName: string;
  name: string;
  description: string;
  kind: FormKind;
  state: PortalFormState;
  closesOn: string | null;
  answeredAt: string | null;
}

export interface PortalFormDto extends PortalFormItemDto {
  purpose: string;
  consentText: string;
  retentionDays: number;
  anonymous: boolean;
  questions: FormQuestion[];
  /** What was given before; empty on an anonymous form, which keeps no link back. */
  answers: Answers;
  consent: ConsentDecision | null;
  /** Whether answers may be sent or changed now. */
  canAnswer: boolean;
  /** Whether consent that was given may be taken back. */
  canWithdraw: boolean;
}

export interface FormAnswerInput {
  answers: Answers;
  /** For a form that asks for consent: whether it is given. */
  consent: boolean | null;
}

export const QUESTION_TYPES: readonly { id: QuestionType; label: string }[] = [
  { id: "text", label: "Short answer" },
  { id: "longText", label: "Long answer" },
  { id: "choice", label: "One choice" },
  { id: "multi", label: "Several choices" },
  { id: "yesNo", label: "Yes or no" },
  { id: "rating", label: "Rating from 1 to 5" },
  { id: "number", label: "Number" },
  { id: "date", label: "Date" },
];

export const FORM_KINDS: readonly { id: FormKind; label: string; hint: string }[] = [
  {
    id: "form",
    label: "Form",
    hint: "Collect details, such as who is coming or what size to order.",
  },
  { id: "survey", label: "Survey", hint: "Ask what people think, in several questions." },
  { id: "poll", label: "Poll", hint: "One question, to see how people lean." },
  { id: "consent", label: "Consent", hint: "Ask permission, and keep the answer for each person." },
];
