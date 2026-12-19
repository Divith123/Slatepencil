/**
 * The question bank (master spec M13): multiple-choice questions that are written, reviewed and
 * approved before any paper may use them, and blueprints that say how a paper is drawn from them.
 * The rules here are shared by the API, which enforces them, and the screens, which say what is
 * wrong before a request is sent.
 */

export type Difficulty = "easy" | "medium" | "hard";

/** A question is `active` until it is retired; a retired one stays in the papers that used it. */
type QuestionStatus = "active" | "retired";

/**
 * Where one version of a question stands. A draft is written; a version in review waits for a
 * second person; an approved one is the question as papers may use it; a superseded one was
 * approved once and stays readable, since papers drawn from it still point at it.
 */
export type QuestionVersionStatus = "draft" | "in-review" | "approved" | "superseded";

/** `draft` is written, `approved` may be drawn from, `retired` is kept for the papers it made. */
export type BlueprintStatus = "draft" | "approved" | "retired";

export type QuestionEventKind =
  | "created"
  | "drafted"
  | "submitted"
  | "approved"
  | "returned"
  | "retired"
  | "reinstated"
  | "drawn";

export const QUESTION_LIMITS = {
  stem: 2000,
  explanation: 2000,
  option: 500,
  minOptions: 2,
  maxOptions: 6,
  tags: 8,
  tag: 40,
  maxMarks: 20,
  note: 500,
  name: 120,
  rules: 20,
  perRule: 100,
} as const;

/** One choice of a question. The key (`correct`) is only ever sent to those who may write papers. */
interface QuestionOptionDto {
  id: string;
  text: string;
  correct?: boolean;
}

interface QuestionOptionInput {
  id?: string;
  text: string;
  correct: boolean;
}

export interface QuestionFields {
  stem: string;
  explanation: string;
  difficulty: Difficulty;
  tags: readonly string[];
  marks: number;
  options: readonly QuestionOptionInput[];
}

export interface QuestionVersionDto {
  id: string;
  version: number;
  status: QuestionVersionStatus;
  stem: string;
  explanation: string;
  difficulty: Difficulty;
  tags: string[];
  marks: number;
  options: QuestionOptionDto[];
  createdByName: string;
  submittedByName: string;
  submittedAt: string | null;
  reviewedByName: string;
  reviewedAt: string | null;
  /** What the reviewer asked to change, when the version was sent back. */
  reviewNote: string;
  /** The approver wrote it, which only the founder may do (nobody else can check their work). */
  selfApproved: boolean;
  /** The viewer wrote this version or sent it for review, so someone else has to approve it. */
  ownWork: boolean;
  /** The viewer may rewrite, send or discard it: its writer, or those who oversee the bank. */
  mayChange: boolean;
}

interface QuestionEventDto {
  id: string;
  kind: QuestionEventKind;
  version: number;
  actorName: string;
  note: string;
  at: string;
}

/** Where a version of a question was used: the paper drawn, and the blueprint and exam behind it. */
interface QuestionUseDto {
  drawId: string;
  drawName: string;
  blueprintId: string;
  blueprintName: string;
  version: number;
  at: string;
}

export interface QuestionDto {
  id: string;
  subjectId: string;
  subjectName: string;
  status: QuestionStatus;
  /** The version papers draw from; null until one is approved. */
  approvedVersion: number | null;
  /** The newest version, whatever its state. */
  latest: { version: number; status: QuestionVersionStatus; stem: string };
  difficulty: Difficulty;
  tags: string[];
  marks: number;
  /** How many papers have drawn any version of it. */
  uses: number;
  updatedAt: string;
}

/** How the whole bank stands, whatever the list is filtered to. */
export interface QuestionCountsDto {
  /** Questions in use that have an approved version, which papers may draw. */
  approved: number;
  /** Questions whose newest version waits for a second person. */
  inReview: number;
  /** Questions whose newest version is still being written. */
  drafts: number;
  retired: number;
}

/** A tag in use in the bank: how many questions carry it, and how many of those papers may draw. */
export interface QuestionTagDto {
  tag: string;
  questions: number;
  ready: number;
}

export interface QuestionListDto {
  questions: QuestionDto[];
  /** How many questions match the filters, of which the page holds `questions.length`. */
  total: number;
  counts: QuestionCountsDto;
}

export interface QuestionDetailDto extends QuestionDto {
  versions: QuestionVersionDto[];
  events: QuestionEventDto[];
  usedIn: QuestionUseDto[];
}

/** Draw `count` approved questions that carry `tag` and have `difficulty`; a rule left open matches any. */
export interface BlueprintRule {
  tag: string | null;
  difficulty: Difficulty | null;
  count: number;
}

interface BlueprintRuleDto extends BlueprintRule {
  /** How many approved questions match it now, so the drawer knows before drawing. */
  available: number;
}

export interface BlueprintDto {
  id: string;
  name: string;
  subjectId: string;
  subjectName: string;
  status: BlueprintStatus;
  rules: BlueprintRuleDto[];
  /** The questions a paper drawn from it holds, if every rule is met. */
  questions: number;
  /** Whether the approved questions in use can meet every rule at once, none drawn twice. */
  drawable: boolean;
  /** The viewer wrote the blueprint, so someone else has to approve it. */
  ownWork: boolean;
  /** The viewer may change or remove it while it is a draft: its writer, or those who oversee the bank. */
  mayChange: boolean;
  createdByName: string;
  approvedByName: string;
  approvedAt: string | null;
  selfApproved: boolean;
  draws: number;
  updatedAt: string;
}

interface PaperQuestionDto {
  position: number;
  questionId: string;
  versionId: string;
  version: number;
  stem: string;
  difficulty: Difficulty;
  tags: string[];
  marks: number;
  options: QuestionOptionDto[];
}

/** The exam paper a drawn paper was made for. */
interface PaperExamLinkDto {
  paperId: string;
  examId: string;
  examName: string;
  className: string;
  maxMarks: number;
  examDate: string | null;
}

export interface PaperDrawSummaryDto {
  id: string;
  name: string;
  subjectId: string;
  subjectName: string;
  blueprintId: string;
  blueprintName: string;
  /** The seed the draw was made with: the same seed over the same bank draws the same paper. */
  seed: string;
  createdByName: string;
  createdAt: string;
  questionCount: number;
  totalMarks: number;
  exam: PaperExamLinkDto | null;
}

/** Who issued a paper, for its letterhead. */
interface PaperLetterheadDto {
  name: string;
  address: string;
  city: string;
  state: string;
  pinCode: string;
  phone: string;
  email: string;
  logo: string | null;
}

export interface PaperDrawDto extends PaperDrawSummaryDto {
  institution: PaperLetterheadDto;
  questions: PaperQuestionDto[];
}

export interface PaperDrawListDto {
  papers: PaperDrawSummaryDto[];
  total: number;
}

/** An exam paper a drawn paper may be made for. */
export interface ExamPaperChoiceDto extends PaperExamLinkDto {
  /** The papers already drawn for it, so a second one is not made by accident. */
  drawn: number;
}

const normalize = (text: string) => text.trim().replace(/\s+/g, " ").toLowerCase();

/** Tags as they are kept: trimmed, lower case, once each, in the order they were given. */
export function normalizeTags(tags: readonly string[]): string[] {
  const seen = new Set<string>();
  const kept: string[] = [];
  for (const tag of tags) {
    const clean = normalize(tag);
    if (clean === "" || seen.has(clean)) continue;
    seen.add(clean);
    kept.push(clean);
  }
  return kept;
}

/** What is wrong with a question, in words; empty when it may be sent for review. */
export function questionProblems(fields: QuestionFields): string[] {
  const problems: string[] = [];
  if (fields.stem.trim() === "") problems.push("Write the question.");
  if (fields.stem.length > QUESTION_LIMITS.stem)
    problems.push(`Keep the question under ${QUESTION_LIMITS.stem} characters.`);
  if (fields.explanation.length > QUESTION_LIMITS.explanation)
    problems.push(`Keep the explanation under ${QUESTION_LIMITS.explanation} characters.`);
  if (
    !Number.isInteger(fields.marks) ||
    fields.marks < 1 ||
    fields.marks > QUESTION_LIMITS.maxMarks
  )
    problems.push(`Marks are a whole number from 1 to ${QUESTION_LIMITS.maxMarks}.`);
  if (normalizeTags(fields.tags).length > QUESTION_LIMITS.tags)
    problems.push(`Use at most ${QUESTION_LIMITS.tags} tags.`);
  if (fields.tags.some((tag) => tag.trim().length > QUESTION_LIMITS.tag))
    problems.push(`Keep a tag under ${QUESTION_LIMITS.tag} characters.`);

  const { options } = fields;
  if (options.length < QUESTION_LIMITS.minOptions || options.length > QUESTION_LIMITS.maxOptions)
    problems.push(
      `Give between ${QUESTION_LIMITS.minOptions} and ${QUESTION_LIMITS.maxOptions} choices.`,
    );
  if (options.some((option) => option.text.trim() === "")) problems.push("Fill in every choice.");
  if (options.some((option) => option.text.length > QUESTION_LIMITS.option))
    problems.push(`Keep a choice under ${QUESTION_LIMITS.option} characters.`);
  const texts = options.map((option) => normalize(option.text)).filter((text) => text !== "");
  if (new Set(texts).size !== texts.length) problems.push("Two choices say the same thing.");
  if (options.filter((option) => option.correct).length !== 1)
    problems.push("Mark exactly one choice as correct.");
  return problems;
}

/** What is wrong with a blueprint's rules, in words; empty when a paper can be drawn from them. */
export function blueprintProblems(rules: readonly BlueprintRule[]): string[] {
  const problems: string[] = [];
  if (rules.length === 0) problems.push("Add at least one rule.");
  if (rules.length > QUESTION_LIMITS.rules)
    problems.push(`Use at most ${QUESTION_LIMITS.rules} rules.`);
  for (const rule of rules) {
    if (!Number.isInteger(rule.count) || rule.count < 1 || rule.count > QUESTION_LIMITS.perRule) {
      problems.push(`Each rule draws from 1 to ${QUESTION_LIMITS.perRule} questions.`);
      break;
    }
  }
  return problems;
}

/** Whether an approved question meets a rule: the tag, if the rule names one, and the difficulty. */
export function meetsRule(
  question: { tags: readonly string[]; difficulty: Difficulty },
  rule: BlueprintRule,
): boolean {
  if (rule.difficulty !== null && rule.difficulty !== question.difficulty) return false;
  return rule.tag === null || question.tags.includes(normalize(rule.tag));
}
