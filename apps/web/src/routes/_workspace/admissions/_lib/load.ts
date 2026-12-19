import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE } from "./admissions-api";
import type { Applicant, StageCounts } from "./types";

/** The first page of applicants, by name, as the list opens. */
export const loadApplicants = () =>
  readFromApi<{ applicants: Applicant[]; total: number; counts: StageCounts }>(
    `/v1/admissions?sort=name&limit=${PAGE_SIZE}`,
    (payload) => ({
      applicants: (payload.applicants as Applicant[]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as StageCounts) ?? ({} as StageCounts),
    }),
    { applicants: [], total: 0, counts: {} as StageCounts },
  );

/** How many applicants are at each stage, for the home screen. One row is asked for: the counts come with any page. */
export const loadStageCounts = () =>
  readFromApi<StageCounts | null>(
    "/v1/admissions?limit=1",
    (payload) => (payload.counts as StageCounts) ?? null,
    null,
  );

/** What the viewer may do with admissions, or a redirect to the dashboard when they may not even look. */
export async function requireAdmissionsAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "admissions.view")) redirect("/dashboard");
  return {
    canEdit: canDo(access.permissions, "admissions.edit"),
    canDelete: canDo(access.permissions, "admissions.delete"),
    // Enrolling adds a student, which takes the right to add students as well.
    canEnroll:
      canDo(access.permissions, "admissions.edit") && canDo(access.permissions, "students.edit"),
  };
}
