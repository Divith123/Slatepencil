import type { InstitutionType } from "../kinds.js";

/** A word in singular and plural, capitalised as it starts a label: "Class", "Classes". */
export interface Noun {
  one: string;
  many: string;
}

/**
 * The things the product names that an institution calls by its own word. Each is a concept, not a
 * word: product copy says `{person}` and never "student", so a training centre reads "learner" and a
 * university reads "student" from the same sentence.
 */
export interface Nouns {
  /** Who is taught: a student, a pupil, a child, a learner. */
  person: Noun;
  /** The group they belong to: a class, a grade, a year, a programme, a course. */
  group: Noun;
  /** A smaller group inside it: a section, a form, a batch. */
  section: Noun;
  /** The adult responsible for them: a guardian, an emergency contact. */
  guardian: Noun;
  /** Who teaches: a teacher, a lecturer, an instructor, a trainer. */
  staff: Noun;
  /** What is taught: a subject, a course, a module. */
  subject: Noun;
  /** The one person who looks after a section: a class teacher, a form tutor, a batch lead. */
  lead: Noun;
  /** A message to everyone: a notice, an announcement. */
  notice: Noun;
  /** One slot of the timetable: a period, a lecture, a session, an activity. */
  period: Noun;
  /** The family member who looks in on their records online: a parent, a family contact. */
  parent: Noun;
  /** The place itself: a school, a college, a university, a centre, an institute. */
  institution: Noun;
  /** Who runs it: a principal, a headteacher, a vice-chancellor, a director. */
  head: Noun;
  /** A test of what was learned: an exam, a test, an assessment. */
  exam: Noun;
  /** The stretch of time work is counted in: an academic year, or a year. */
  academicYear: Noun;
  /** How the year is divided, as the institution said in its registration: a term, a semester. */
  term: Noun;
  /** What a family is handed to say how they did: a report card, a progress report. */
  reportCard: Noun;
}

/** Labels that are names of things rather than nouns used in a sentence. */
export interface Labels {
  /** What a person on the register is numbered by: "Admission no.", "Roll no.", "Student ID". */
  idNumber: string;
  /** The day they joined, as a field reads: "Admitted on", "Enrolled on". */
  joined: string;
  /** The same as a column of a sheet: "Admission date", "Enrolment date". */
  joinDate: string;
  /** The part of the product that takes in new people: "Admissions", "Enrolments". */
  admissions: string;
  /** Its list of people who asked but have not applied: "Admission leads", "Enquiries". */
  leads: string;
}

/**
 * The names of modules that differ by kind of institution. A module is the same feature
 * everywhere; only its name follows the institution, so a school sees Homework where a college
 * sees Assignments.
 */
export interface ModuleNames {
  timetable: string;
  curriculum: string;
  homework: string;
  conduct: string;
  learningSupport: string;
  financialAid: string;
  internships: string;
  events: string;
  residence: string;
  meals: string;
  campuses: string;
  academicYears: string;
}

/** Real examples in the institution's words, to show what to type into a field. */
export interface Samples {
  /** A couple of examples of a group, "like B.Com or B.Tech"; empty where the name says it all. */
  groupExample: string;
  /** Names of sections as they are typed: "A, B, C", "Morning, Evening". */
  sectionExample: string;
  /** The name of one group as it would be typed: "Class 5", "B.Com", "JEE preparation". */
  groupSample: string;
  /** How old a person in a group of this kind usually is, for a sample date of birth. */
  typicalAge: number;
  /** The name of a line of the fee structure: "Tuition – Term 1". */
  feeExample: string;
  /** What is taught, as it is typed in a list. */
  subjectExample: string;
  /** Days the institution puts on its calendar: "Sports day, Diwali, Parents' evening". */
  eventExample: string;
  /** Names of tests in a year: "Term 1, Unit test 2, Final". */
  examExample: string;
}

/** The stages of schooling, as classes are stored: each class may name the one it belongs to. */
export type StageId = "pre-primary" | "primary" | "middle" | "secondary" | "senior-secondary";

/**
 * One stage of schooling as a country runs it: what it is called ("Elementary", "Junior high",
 * "Sixth form") and the name of each year in it, in order ("Reception", "Year 1"; "JSS 1").
 */
export interface SchoolStage {
  id: StageId;
  label: string;
  years: readonly string[];
}

interface Structure {
  /** Whether groups are the stages of schooling, which come with ready-made lists. */
  hasStages: boolean;
  /** The stages this country's schools run, in the order a child moves through them. */
  schoolStages: readonly SchoolStage[];
}

/**
 * Everything an institution calls by its own word. `type` and `kind` are kept beside the words for
 * the few decisions that are about the institution and not about wording (which modules it has).
 */
export interface Terms extends Nouns, Labels, Samples, Structure {
  type: InstitutionType;
  kind: string;
  modules: ModuleNames;
}

/** A change a rule makes: any of the words, and any module names. */
export type TermsPatch = Partial<Nouns & Labels & Samples & Structure> & {
  modules?: Partial<ModuleNames>;
};

/** The institution, as far as its words depend on it: what onboarding asked. */
export interface InstitutionProfile {
  type: InstitutionType;
  kind: string;
  /** ISO 3166-1 alpha-2, upper case; empty when not given. */
  country: string;
  /** How the year is divided (`TERM_SYSTEMS`); empty when not given. */
  termSystem: string;
  /** The levels taught (`levelsFor`). */
  levels: readonly string[];
}

/**
 * When a rule applies. Every field given must match; a list matches any of its values. A rule
 * with no field applies to every institution.
 */
export interface Match {
  type?: readonly InstitutionType[];
  kind?: readonly string[];
  country?: readonly string[];
  termSystem?: readonly string[];
  /** Applies when the institution teaches at least one of these levels. */
  level?: readonly string[];
}

export interface Rule {
  /** A name for the rule, so a test or a reviewer can say which one gave a word. */
  id: string;
  when: Match;
  set: TermsPatch;
}
