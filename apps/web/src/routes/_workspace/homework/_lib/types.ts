import {
  HOMEWORK_STATE_LABELS,
  type HomeworkCountsDto,
  type HomeworkDetailDto,
  type HomeworkDto,
  type HomeworkProgress,
  type HomeworkState,
  type HomeworkSubmissionDto,
} from "@/lib/domain/homework";

export type { HomeworkProgress, HomeworkState };
export type Homework = HomeworkDto;
export type HomeworkCounts = HomeworkCountsDto;
export type HomeworkRow = HomeworkSubmissionDto;
export type HomeworkDetail = HomeworkDetailDto;

export const STATE_LABELS = HOMEWORK_STATE_LABELS;

export interface HomeworkQuery {
  q: string;
  classId: string;
  subjectId: string;
  due: string;
}

/** A subject the institution teaches, which work can be set in. */
export interface SubjectChoice {
  id: string;
  name: string;
  code: string;
}
