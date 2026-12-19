import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { ApplicantRecordPage } from "../_components/applicant/applicant-record-page";
import { requireAdmissionsAccess } from "../_lib/load";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";

/** One applicant on a page of their own: details and papers beside the timeline, notes, tasks and meetings. */
async function ApplicantPage({ params }: { params: Promise<{ id: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, classes, members, { id }] = await Promise.all([
    requireReadyWorkspace(),
    requireAdmissionsAccess(),
    loadClasses(),
    loadMembers(),
    params,
  ]);

  return <ApplicantRecordPage applicantId={id} classes={classes} members={members} {...access} />;
}

export const Route = createFileRoute("/_workspace/admissions/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(ApplicantPage, { params }),
  component: PageOutput,
});
