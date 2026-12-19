import { canDo, loadAccess } from "@/lib/auth/permissions";
import { readFromApi } from "@/lib/api/read";
import { redirect } from "@/lib/nav";

import { PAGE_SIZE } from "./staff-api";
import type { InviteRole, StaffMember } from "./types";
import { loadRoles } from "@/lib/directory/members";

/** The first page of staff, name order, as the list opens. */
export const loadStaff = () =>
  readFromApi<{ staff: StaffMember[]; total: number }>(
    `/v1/staff?sort=name&limit=${PAGE_SIZE}`,
    (payload) => ({
      staff: (payload.staff as StaffMember[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { staff: [], total: 0 },
  );

/** The roles someone can be invited with, if the viewer may invite at all. */
async function loadInviteRoles(canInvite: boolean): Promise<InviteRole[]> {
  if (!canInvite) return [];
  return (await loadRoles())
    .filter((role) => role.assignable)
    .map(({ id, label, description }) => ({ id, label, description }));
}

/** What the viewer may do with staff, or a redirect to the dashboard when they may not even look. */
export async function requireStaffAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "staff.view")) redirect("/dashboard");
  const canEdit = canDo(access.permissions, "staff.edit");
  const canInvite = canEdit && canDo(access.permissions, "settings.members");
  return {
    canEdit,
    canInvite,
    canDelete: canDo(access.permissions, "staff.delete"),
    roles: await loadInviteRoles(canInvite),
  };
}
