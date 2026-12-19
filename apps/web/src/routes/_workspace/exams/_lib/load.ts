import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE } from "./exams-api";
import type { Exam, ExamYear } from "./types";

/** The academic years exams are filed under, and which one is running. */
export const loadYears = () =>
  readFromApi<{ years: ExamYear[]; currentId: string | null }>(
    "/v1/exams/years",
    (payload) => ({
      years: (payload.years as ExamYear[]) ?? [],
      currentId: typeof payload.currentId === "string" ? payload.currentId : null,
    }),
    { years: [], currentId: null },
  );

/** The first page of exams, as the list opens: those of the year running, when there is one. */
export const loadExams = (yearId: string | null) =>
  readFromApi<{ exams: Exam[]; total: number }>(
    `/v1/exams?limit=${PAGE_SIZE}${yearId ? `&yearId=${encodeURIComponent(yearId)}` : ""}`,
    (payload) => ({
      exams: (payload.exams as Exam[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { exams: [], total: 0 },
  );

/** What the viewer may do with exams, or a redirect to the dashboard when they may not even look. */
export async function requireExamsAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "exams.view")) redirect("/dashboard");
  return {
    canEdit: canDo(access.permissions, "exams.edit"),
    canDelete: canDo(access.permissions, "exams.delete"),
  };
}
