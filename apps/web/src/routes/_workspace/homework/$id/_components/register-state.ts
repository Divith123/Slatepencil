import type { MarkInput } from "../../_lib/homework-api";
import {
  STATE_LABELS,
  type HomeworkDetail,
  type HomeworkRow,
  type HomeworkState,
} from "../../_lib/types";

export { STATE_LABELS };

export const STATE_COLORS: Record<HomeworkState, "gray" | "sky" | "green" | "pink"> = {
  assigned: "gray",
  submitted: "sky",
  returned: "green",
  excused: "pink",
};

const STATE_LETTERS: Record<HomeworkState, string> = {
  assigned: "A",
  submitted: "S",
  returned: "R",
  excused: "E",
};

export const STATE_OPTIONS = (Object.keys(STATE_LABELS) as HomeworkState[]).map((state) => ({
  value: state,
  label: STATE_LETTERS[state],
  "aria-label": STATE_LABELS[state],
}));

/** What one learner's row holds on screen while it is being marked. */
export interface Draft {
  state: HomeworkState;
  handedOn: string | null;
  note: string;
  feedback: string;
}

export const draftOf = (row: HomeworkRow): Draft => ({
  state: row.state,
  handedOn: row.handedOn,
  note: row.note,
  feedback: row.feedback,
});

export const draftsOf = (homework: HomeworkDetail): Map<string, Draft> =>
  new Map(homework.rows.map((row) => [row.studentId, draftOf(row)]));

/** What a saved row has to carry before the server will take it, in the words it uses. */
export function markOf(studentId: string, draft: Draft): MarkInput {
  if (draft.state === "assigned") return { studentId, state: "assigned" };
  if (draft.state === "excused") return { studentId, state: "excused", note: draft.note };
  const handIn = { studentId, state: draft.state, handedOn: draft.handedOn, note: draft.note };
  // Feedback belongs to the return, and the learner's note stays as handed in.
  return draft.state === "returned"
    ? { ...handIn, state: "returned", feedback: draft.feedback }
    : handIn;
}

/** Whether the draft is complete enough to be sent: the server would refuse the rest. */
export function draftIsWhole(draft: Draft): boolean {
  if (draft.state === "submitted" || draft.state === "returned") {
    if (draft.handedOn === null || draft.handedOn === "") return false;
  }
  if (draft.state === "returned" && draft.feedback.trim() === "") return false;
  if (draft.state === "excused" && draft.note.trim() === "") return false;
  return true;
}
