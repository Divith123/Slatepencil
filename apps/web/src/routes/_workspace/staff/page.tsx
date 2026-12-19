import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { StaffView } from "./_components/list/staff-view";
import { loadStaff, requireStaffAccess } from "./_lib/load";

async function StaffPage({ searchParams }: { searchParams: Promise<{ open?: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, initial, { open }] = await Promise.all([
    requireReadyWorkspace(),
    requireStaffAccess(),
    loadStaff(),
    searchParams,
  ]);

  return <StaffView initial={initial} {...access} initialOpenId={open} />;
}

export const Route = createFileRoute("/_workspace/staff/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(StaffPage, { params, search: deps }),
  component: PageOutput,
});
