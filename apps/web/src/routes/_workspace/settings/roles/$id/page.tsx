import { canDo } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound, redirect } from "@/lib/nav";

import { readRecordRoute, type RecordPageProps } from "../../_lib/route";
import { RoleView } from "../_components/role-view";
import { loadMembers, loadRoles } from "@/lib/directory/members";

async function RolePage(props: RecordPageProps) {
  const { id, tab, access } = await readRecordRoute(props);
  if (
    !access ||
    !(canDo(access.permissions, "settings.members") || canDo(access.permissions, "settings.roles"))
  ) {
    redirect("/dashboard");
  }

  const [roles, members] = await Promise.all([loadRoles(), loadMembers()]);
  const role = roles.find((candidate) => candidate.id === id);
  if (!role) notFound();

  return (
    <RoleView
      role={role}
      members={members.filter((member) => member.role === role.id)}
      initialTab={tab}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/roles/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(RolePage, { params }),
  component: PageOutput,
});
