import type { HomeworkProgress } from "./types";

/**
 * One line for the register column: how many handed in or were returned, and the late, missing
 * and excused who need a word of their own.
 */
export function progressText(progress: HomeworkProgress): string {
  const inWords = progress.submitted + progress.returned;
  const parts = [`${inWords} of ${progress.students} in`];
  if (progress.late > 0) parts.push(`${progress.late} late`);
  if (progress.missing > 0) parts.push(`${progress.missing} missing`);
  if (progress.excused > 0) parts.push(`${progress.excused} excused`);
  return parts.join(" · ");
}
