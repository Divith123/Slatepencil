import { canDo } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound, redirect } from "@/lib/nav";

import { readRecordRoute, type RecordPageProps } from "../../_lib/route";
import { MemberView } from "../_components/member-view";
import { loadMember } from "../_lib/load";
import { loadRoles } from "@/lib/directory/members";

async function MemberPage(props: RecordPageProps) {
  const { id, tab, access } = await readRecordRoute(props);
  if (!access || !canDo(access.permissions, "settings.members")) redirect("/settings/members");

  const [member, roles] = await Promise.all([loadMember(id), loadRoles()]);
  if (!member) notFound();

  return <MemberView member={member} roles={roles} initialTab={tab} />;
}

export const Route = createFileRoute("/_workspace/settings/members/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(MemberPage, { params }),
  component: PageOutput,
});
