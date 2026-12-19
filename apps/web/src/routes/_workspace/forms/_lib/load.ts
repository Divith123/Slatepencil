import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import type { FormCountsDto, FormDetailDto, FormListDto } from "@/lib/domain/forms";

import { readFromApi } from "@/lib/api/read";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { PAGE_SIZE } from "./forms-api";

const NO_COUNTS: FormCountsDto = { draft: 0, open: 0, closed: 0, waiting: 0, answered: 0 };
const area = (id: string) => `/v1/forms/${encodeURIComponent(id)}`;

/** The first page of forms, the newest change first, with how many stand where. */
export const loadForms = () =>
  readFromApi<FormListDto>(
    `/v1/forms?limit=${PAGE_SIZE}`,
    (payload) => ({
      forms: (payload.forms as FormListDto["forms"]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as FormCountsDto) ?? NO_COUNTS,
    }),
    { forms: [], total: 0, counts: NO_COUNTS },
  );

/** One form with its questions; null when it is not this institution's, or not the viewer's to see. */
export const loadForm = (id: string) =>
  readFromApi<FormDetailDto | null>(
    area(id),
    (payload) => (payload.form as FormDetailDto) ?? null,
    null,
  );

/** What the viewer may do with forms, or a redirect to the dashboard when they may not look. */
async function requireFormsAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "forms.view")) redirect("/dashboard");
  return {
    canEdit: canDo(access.permissions, "forms.edit"),
    canErase: canDo(access.permissions, "forms.delete"),
  };
}

/** What every page of the module needs before it loads: the workspace is ready, and the rights. */
export async function openModule() {
  const [, access] = await Promise.all([requireReadyWorkspace(), requireFormsAccess()]);
  return access;
}
