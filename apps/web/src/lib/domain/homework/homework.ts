/**
 * Homework as it crosses the API. A teacher sets one assignment for a class — or one section of
 * it — in one subject, with a day it is due. Each learner's work is one submission, recorded by
 * the teacher until the learner portal exists: handed in, returned with feedback, or excused.
 * Whether work is late or missing is never stored; it is derived from the due day at read time,
 * so correcting the due day re-derives it honestly.
 */

/** The state of one learner's work. `excused` means the work is not counted for that learner. */
export type HomeworkState = "assigned" | "submitted" | "returned" | "excused";

export const HOMEWORK_STATE_LABELS: Record<HomeworkState, string> = {
  assigned: "Assigned",
  submitted: "Submitted",
  returned: "Returned",
  excused: "Excused",
};

/** How far one assignment's work has come, across everyone it reaches. */
export interface HomeworkProgress {
  students: number;
  submitted: number;
  returned: number;
  /** Handed in after the due day. */
  late: number;
  /** Not handed in and past due. */
  missing: number;
  excused: number;
}

/** One assignment as the register lists it. */
export interface HomeworkDto {
  id: string;
  class: { id: string; name: string };
  /** Set when the work was given to one section; null when the whole class was set it. */
  section: { id: string; name: string } | null;
  subject: { id: string; name: string };
  title: string;
  /** The day it is due, in the institution's calendar: `YYYY-MM-DD`. */
  dueOn: string;
  assignedByName: string;
  progress: HomeworkProgress;
  /** Whether the person asking teaches it, or oversees homework. */
  mine: boolean;
}

/** What the strip on the list shows: `open` counts assignments, the rest count learners' work. */
export interface HomeworkCountsDto {
  /** Assignments not past due yet. */
  open: number;
  missing: number;
  late: number;
}

/** One learner's work as the register shows it. */
export interface HomeworkSubmissionDto {
  studentId: string;
  admissionNumber: string | null;
  name: string;
  /** For an assignment to the whole class: which section the learner is in. */
  sectionName: string | null;
  state: HomeworkState;
  /** How many hand-in cycles the work has had: 1 a first hand-in, 2 a re-submission. */
  turn: number;
  handedOn: string | null;
  /** The learner's note when handed in, or the reason when excused. */
  note: string;
  feedback: string;
  returnedAt: string | null;
  returnedByName: string;
  /** Derived at read time, never stored. */
  late: boolean;
  missing: boolean;
}

export interface HomeworkDetailDto extends HomeworkDto {
  instructions: string;
  rows: HomeworkSubmissionDto[];
  today: string;
  can: { evaluate: boolean; edit: boolean; delete: boolean };
}

/** Whether a hand-in was after the due day. Late work is still work handed in. */
export const isLateHandIn = (handedOn: string | null, dueOn: string): boolean =>
  handedOn !== null && handedOn > dueOn;

/** Whether work still owed is past its due day. Excused work is never missing. */
export const isMissingWork = (state: HomeworkState, dueOn: string, today: string): boolean =>
  state === "assigned" && dueOn < today;

/** How much of the work has come in: handed in or returned, of those not excused. */
export const completionOf = (progress: HomeworkProgress): number | null => {
  const owed = progress.students - progress.excused;
  return owed === 0 ? null : Math.floor(((progress.submitted + progress.returned) / owed) * 100);
};

/**
 * Whether moving a submission from `from` to `to` is another hand-in cycle: a first hand-in, a
 * re-submission after a return, or work taken up again after an excuse. Correcting a row in the
 * state it is already in, or returning work just handed in, is the same cycle.
 */
export function bumpsTurn(from: HomeworkState, to: HomeworkState): boolean {
  return (to === "submitted" || to === "returned") && from !== "submitted" && from !== to;
}

/** What a submission row holds now, as the move validator needs it. */
export interface HomeworkMarkState {
  handedOn: string | null;
  note: string;
  feedback: string;
}

/** One learner's mark in the register, as the person recording it sends it. */
export interface HomeworkMarkInput {
  /** The state the work should end in. */
  state: HomeworkState;
  /** The day the work was handed in, `YYYY-MM-DD`. */
  handedOn?: string | null;
  note?: string;
  feedback?: string;
}

const DAY_PATTERN = /^\d{4}-\d{2}-\d{2}$/;

/**
 * What is wrong with a mark before it is applied, in words for the person recording it. `from` is
 * the state the row is in now; `mark.state` is the one it should end in. An empty list means the
 * mark can be applied. The one move it refuses outright — returned work excused — is refused with
 * a conflict by the API, so the history of evaluated work is never rewritten into an excuse.
 */
export function homeworkMarkProblems(
  from: HomeworkState,
  mark: HomeworkMarkInput,
  current: HomeworkMarkState,
  today: string,
): string[] {
  const to = mark.state;
  const problems: string[] = [];
  if (from === "returned" && to === "excused") {
    return ["Work that has been returned cannot be excused — take the return back first."];
  }
  const handedOn = mark.handedOn === undefined ? current.handedOn : mark.handedOn;
  const feedback = mark.feedback ?? current.feedback;
  if (handedOn !== null && !DAY_PATTERN.test(handedOn)) {
    problems.push("Write the hand-in day as YYYY-MM-DD.");
  }
  if (handedOn !== null && handedOn > today) {
    problems.push("The hand-in day cannot be after today.");
  }
  if (to === "assigned") {
    if (mark.handedOn != null) problems.push("Assigned work has no hand-in to keep.");
    if (mark.note !== undefined && mark.note.trim() !== "") {
      problems.push("Assigned work has no note to keep.");
    }
    if (mark.feedback !== undefined && mark.feedback.trim() !== "") {
      problems.push("Assigned work has no feedback to keep.");
    }
  }
  if (to === "submitted" || to === "returned") {
    if (handedOn === null) problems.push("Record the day the work was handed in.");
    if (to === "returned" && feedback.trim() === "") {
      problems.push("Returning work needs feedback for the learner.");
    }
    if (to === "submitted" && mark.feedback !== undefined && mark.feedback.trim() !== "") {
      problems.push("Feedback is recorded when the work is returned.");
    }
    if (to === "returned" && mark.note !== undefined && mark.note.trim() !== "") {
      problems.push("The learner's note is kept from the hand-in.");
    }
  }
  if (to === "excused") {
    if (mark.note === undefined || mark.note.trim() === "") {
      problems.push("Excusing work needs a reason.");
    }
    if (mark.handedOn != null) problems.push("An excused submission keeps no hand-in day.");
    if (mark.feedback !== undefined && mark.feedback.trim() !== "") {
      problems.push("An excused submission keeps no feedback.");
    }
  }
  return problems;
}
