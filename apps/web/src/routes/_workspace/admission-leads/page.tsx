import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { requireAdmissionsAccess } from "../admissions/_lib/load";
import { LeadsView } from "./_components/leads-view";
import { loadLeads } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";

async function AdmissionLeadsPage({ searchParams }: { searchParams: Promise<{ open?: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, classes, members, initial, { open }] = await Promise.all([
    requireReadyWorkspace(),
    requireAdmissionsAccess(),
    loadClasses(),
    loadMembers(),
    loadLeads(),
    searchParams,
  ]);

  return (
    <LeadsView
      initial={initial}
      classes={classes}
      members={members}
      {...access}
      initialOpenId={open}
    />
  );
}

export const Route = createFileRoute("/_workspace/admission-leads/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(AdmissionLeadsPage, { params, search: deps }),
  component: PageOutput,
});
