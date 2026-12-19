/**
 * Academic planning as it crosses the API. A syllabus is what one class learns in one subject in
 * one academic year: units of topics, each with its outcomes and the day it should be taught by.
 * The plan is kept in versions. A draft can change; publishing it makes it the plan everyone
 * follows and keeps the one before it, read-only. A topic keeps its `lineage` from one version to
 * the next, so what a section has already covered carries over to the new plan.
 */

/** A version in the making, the plan in force, or a plan a later one replaced. */
type SyllabusVersionStatus = "draft" | "published" | "superseded";

export interface SyllabusTopicInput {
  /** Kept from the topic it continues; a new topic is given one. */
  lineage?: string;
  title: string;
  /** What a learner should be able to do after it, one per line. */
  outcomes: string;
  /** The day it should have been taught by, `YYYY-MM-DD`, or none. */
  plannedBy: string | null;
  /** How many lessons it is planned to take. */
  lessons: number;
}

export interface SyllabusUnitInput {
  title: string;
  topics: SyllabusTopicInput[];
}

export interface SyllabusTopicDto extends SyllabusTopicInput {
  id: string;
  lineage: string;
  unit: string;
}

interface SyllabusVersionDto {
  id: string;
  version: number;
  status: SyllabusVersionStatus;
  note: string;
  topicCount: number;
  createdByName: string;
  publishedAt: string | null;
  publishedByName: string;
}

/** Where one section (or a class with none) stands against the plan in force. */
interface SectionProgressDto {
  /** Null for a class taught without sections. */
  sectionId: string | null;
  name: string;
  /** Who teaches this subject to it, from the timetable. */
  teachers: string[];
  progress: Progress;
  /** Lineages of the topics it has covered, with the day and who marked it. */
  covered: { lineage: string; coveredOn: string; markedByName: string; note: string }[];
  /** Whether the person asking may mark topics covered for it. */
  canMark: boolean;
}

export interface SyllabusDto {
  id: string;
  year: { id: string; name: string; locked: boolean };
  class: { id: string; name: string };
  subject: { id: string; name: string };
  /** The version in force, or null before the first is published. */
  published: number | null;
  hasDraft: boolean;
  /** Across all its sections. */
  progress: Progress;
  sectionCount: number;
  updatedAt: string;
}

export interface SyllabusDetailDto extends SyllabusDto {
  /** The topics of the version in force, in order. */
  topics: SyllabusTopicDto[];
  /** The draft's topics, for those who may change the plan; null when there is no draft. */
  draft: { note: string; topics: SyllabusTopicDto[] } | null;
  versions: SyllabusVersionDto[];
  sections: SectionProgressDto[];
  today: string;
  can: { plan: boolean; remove: boolean };
}

/** How far a set of topics is taught, against today. */
export interface Progress {
  total: number;
  covered: number;
  /** Past their planned day and not covered yet. */
  behind: number;
  /** Planned by today: those whose day has come, covered or not. */
  due: number;
}

const NO_PROGRESS: Progress = { total: 0, covered: 0, behind: 0, due: 0 };

/**
 * Where a section stands: of the topics in the plan, how many it covered, how many were due by
 * today and how many of those it has not reached. Coverage of a topic no longer in the plan is not
 * counted.
 */
export function progressOf(
  topics: readonly { lineage: string; plannedBy: string | null }[],
  covered: ReadonlySet<string>,
  today: string,
): Progress {
  let done = 0;
  let behind = 0;
  let due = 0;
  for (const topic of topics) {
    const isCovered = covered.has(topic.lineage);
    const isDue = topic.plannedBy !== null && topic.plannedBy < today;
    if (isCovered) done += 1;
    if (isDue) due += 1;
    if (isDue && !isCovered) behind += 1;
  }
  return { total: topics.length, covered: done, behind, due };
}

/** The progress of several sections taken together, as the list shows one syllabus. */
export function sumProgress(list: readonly Progress[]): Progress {
  return list.reduce(
    (sum, one) => ({
      total: sum.total + one.total,
      covered: sum.covered + one.covered,
      behind: sum.behind + one.behind,
      due: sum.due + one.due,
    }),
    NO_PROGRESS,
  );
}

/** A whole percentage, rounded down, so 99.6% never reads as finished. */
export const percentOf = (part: number, whole: number): number =>
  whole === 0 ? 0 : Math.floor((part / whole) * 100);

/** The longest a plan may grow, so one save stays one reasonable request. */
const SYLLABUS_LIMITS = { units: 40, topicsPerUnit: 60, topics: 400, lessons: 200 } as const;

/**
 * What is wrong with a plan before it is saved, in words for the person writing it. An empty list
 * means it can be saved; a plan with no topics can be saved as a draft but not published.
 */
export function planProblems(units: readonly SyllabusUnitInput[]): string[] {
  const problems: string[] = [];
  if (units.length > SYLLABUS_LIMITS.units) {
    problems.push(`Keep it to ${SYLLABUS_LIMITS.units} units.`);
  }
  let count = 0;
  const lineages = new Set<string>();
  units.forEach((unit, u) => {
    const where = `Unit ${u + 1}`;
    if (unit.title.trim() === "") problems.push(`${where} needs a title.`);
    if (unit.topics.length > SYLLABUS_LIMITS.topicsPerUnit) {
      problems.push(`${where} has more than ${SYLLABUS_LIMITS.topicsPerUnit} topics.`);
    }
    unit.topics.forEach((topic, t) => {
      count += 1;
      const at = `${where}, topic ${t + 1}`;
      if (topic.title.trim() === "") problems.push(`${at} needs a title.`);
      if (
        !Number.isInteger(topic.lessons) ||
        topic.lessons < 0 ||
        topic.lessons > SYLLABUS_LIMITS.lessons
      ) {
        problems.push(`${at}: lessons is a whole number up to ${SYLLABUS_LIMITS.lessons}.`);
      }
      if (topic.plannedBy !== null && !/^\d{4}-\d{2}-\d{2}$/.test(topic.plannedBy)) {
        problems.push(`${at}: the planned day is written as YYYY-MM-DD.`);
      }
      if (topic.lineage) {
        if (lineages.has(topic.lineage)) problems.push(`${at} repeats another topic.`);
        lineages.add(topic.lineage);
      }
    });
  });
  if (count > SYLLABUS_LIMITS.topics) {
    problems.push(`Keep it to ${SYLLABUS_LIMITS.topics} topics in all.`);
  }
  return problems;
}

/** The plan's topics grouped back into units, in order, for editing. */
export function unitsOf(topics: readonly SyllabusTopicDto[]): SyllabusUnitInput[] {
  const units: SyllabusUnitInput[] = [];
  for (const topic of topics) {
    const last = units.at(-1);
    const input: SyllabusTopicInput = {
      lineage: topic.lineage,
      title: topic.title,
      outcomes: topic.outcomes,
      plannedBy: topic.plannedBy,
      lessons: topic.lessons,
    };
    if (last && last.title === topic.unit) last.topics.push(input);
    else units.push({ title: topic.unit, topics: [input] });
  }
  return units;
}
