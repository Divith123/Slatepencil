import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { MembersView } from "./_components/members-view";
import { loadInvitations, loadSecurityEvents } from "./_lib/load";
import { loadMembers, loadRoles } from "@/lib/directory/members";

async function MembersPage({ searchParams }: { searchParams: Promise<{ tab?: string }> }) {
  const [, access, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    searchParams,
  ]);
  if (!access) redirect("/dashboard");

  const canManage = canDo(access.permissions, "settings.members");
  const canSeeRoles = canManage || canDo(access.permissions, "settings.roles");
  const canSeeLog = canDo(access.permissions, "settings.security");
  const [members, invitations, roles, events] = await Promise.all([
    loadMembers(),
    canManage ? loadInvitations() : [],
    canSeeRoles ? loadRoles() : [],
    canSeeLog ? loadSecurityEvents() : [],
  ]);

  return (
    <MembersView
      access={access}
      members={members}
      invitations={invitations}
      roles={roles}
      events={events}
      initialTab={tab}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/members/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(MembersPage, { params, search: deps }),
  component: PageOutput,
});
