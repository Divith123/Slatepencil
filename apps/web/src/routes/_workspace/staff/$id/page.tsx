import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { StaffRecordPage } from "../_components/record/staff-record-page";
import { requireStaffAccess } from "../_lib/load";

/** One staff member on a page of their own: details beside the timeline, notes, tasks, files and meetings. */
async function StaffMemberPage({ params }: { params: Promise<{ id: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, { id }] = await Promise.all([
    requireReadyWorkspace(),
    requireStaffAccess(),
    params,
  ]);

  return <StaffRecordPage staffId={id} {...access} />;
}

export const Route = createFileRoute("/_workspace/staff/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(StaffMemberPage, { params }),
  component: PageOutput,
});
