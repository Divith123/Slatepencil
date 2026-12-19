import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { requireWorkspaceSettings } from "../../_lib/route";
import { FlowEditor } from "../_components/flow-editor";
import { loadFlow } from "../_lib/load";
import { loadMembers, loadRoles } from "@/lib/directory/members";

/** One flow: its steps, its escalation, and a way to try it. Only those who run the institution. */
async function FlowPage({ params }: { params: Promise<{ id: string }> }) {
  const [{ workspace }, , { id }, access, roles, members] = await Promise.all([
    requireReadyWorkspace(),
    requireWorkspaceSettings(),
    params,
    loadAccess(),
    loadRoles(),
    loadMembers(),
  ]);
  const flow = await loadFlow(id);
  if (!flow) notFound();

  return (
    <FlowEditor
      initial={flow}
      roles={roles}
      members={members}
      me={access?.memberId ?? ""}
      currency={workspace.currency}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/workflows/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(FlowPage, { params }),
  component: PageOutput,
});
