import type {
  BlueprintStatus,
  Difficulty,
  PaperDrawSummaryDto,
  QuestionEventKind,
  QuestionVersionStatus,
} from "@/lib/domain/questions";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

export const DIFFICULTY_LABELS: Record<Difficulty, string> = {
  easy: "Easy",
  medium: "Medium",
  hard: "Hard",
};

export const DIFFICULTY_COLORS: Record<Difficulty, TagColor> = {
  easy: "green",
  medium: "amber",
  hard: "red",
};

export const VERSION_STATUS: Record<QuestionVersionStatus, { label: string; color: TagColor }> = {
  draft: { label: "Draft", color: "sky" },
  "in-review": { label: "In review", color: "amber" },
  approved: { label: "Approved", color: "green" },
  superseded: { label: "Replaced", color: "gray" },
};

export const BLUEPRINT_STATUS: Record<BlueprintStatus, { label: string; color: TagColor }> = {
  draft: { label: "Draft", color: "sky" },
  approved: { label: "Approved", color: "green" },
  retired: { label: "Retired", color: "gray" },
};

export const EVENT_LABELS: Record<QuestionEventKind, string> = {
  created: "Started",
  drafted: "Started a new version",
  submitted: "Sent for review",
  approved: "Approved",
  returned: "Sent back",
  retired: "Taken out of use",
  reinstated: "Put back in use",
  drawn: "Drawn into a paper",
};

/** The question on one line, for a table row. */
export const oneLine = (stem: string): string => stem.replace(/\s+/g, " ").trim();

/** A letter for a choice by its place: A, B, C. */
export const choiceLetter = (index: number): string => String.fromCharCode(65 + index);

/** Whether a paper adds up to a different number of marks than the exam paper it was drawn for. */
export const marksDiffer = (paper: PaperDrawSummaryDto): boolean =>
  paper.exam !== null && paper.exam.maxMarks !== paper.totalMarks;
