import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { OverviewView } from "./_components/overview/overview-view";
import { loadOverview, loadPosting } from "./_lib/load";

async function AttendancePage({ searchParams }: { searchParams: Promise<{ date?: string }> }) {
  const { date } = await searchParams;
  const [access, overview, posting] = await Promise.all([
    loadAccess(),
    loadOverview(date),
    loadPosting(),
  ]);
  if (!access || !overview) redirect("/dashboard");

  return (
    <OverviewView
      initial={overview}
      posting={posting}
      canEdit={canDo(access.permissions, "attendance.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/attendance/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(AttendancePage, { params, search: deps }),
  component: PageOutput,
});
