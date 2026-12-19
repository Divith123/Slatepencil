import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { AdmissionsView } from "./_components/board/admissions-view";
import { loadApplicants, requireAdmissionsAccess } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";

async function AdmissionsPage({ searchParams }: { searchParams: Promise<{ open?: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, classes, members, initial, { open }] = await Promise.all([
    requireReadyWorkspace(),
    requireAdmissionsAccess(),
    loadClasses(),
    loadMembers(),
    loadApplicants(),
    searchParams,
  ]);

  return (
    <AdmissionsView
      initial={initial}
      classes={classes}
      members={members}
      {...access}
      initialOpenId={open}
    />
  );
}

export const Route = createFileRoute("/_workspace/admissions/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(AdmissionsPage, { params, search: deps }),
  component: PageOutput,
});
