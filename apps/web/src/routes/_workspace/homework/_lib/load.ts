import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE } from "./homework-api";
import type { Homework, HomeworkCounts, SubjectChoice } from "./types";

/** The first page of assignments, in the day order they are due. */
export const loadHomework = () =>
  readFromApi<{ assignments: Homework[]; total: number }>(
    `/v1/homework?limit=${PAGE_SIZE}`,
    (payload) => ({
      assignments: (payload.assignments as Homework[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { assignments: [], total: 0 },
  );

/** The strip on the list: work not past due, learners who owe, hand-ins after the day. */
export const loadCounts = () =>
  readFromApi<HomeworkCounts>(
    "/v1/homework/counts",
    (payload) => ({
      open: Number(payload.open) || 0,
      missing: Number(payload.missing) || 0,
      late: Number(payload.late) || 0,
    }),
    { open: 0, missing: 0, late: 0 },
  );

/** The subjects work can be set in. */
export const loadSubjects = () =>
  readFromApi<SubjectChoice[]>(
    "/v1/homework/subjects",
    (payload) => (payload.subjects as SubjectChoice[]) ?? [],
    [],
  );

/** What the viewer may do with homework, or a redirect to the dashboard when they may not even look. */
export async function requireHomeworkAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "homework.view")) redirect("/dashboard");
  return {
    canEdit: canDo(access.permissions, "homework.edit"),
    canDelete: canDo(access.permissions, "homework.delete"),
  };
}
