import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { PeriodsView } from "../_components/periods/periods-view";
import { loadPeriods } from "../_lib/load";

async function AttendancePeriodsPage({
  searchParams,
}: {
  searchParams: Promise<{ date?: string }>;
}) {
  const { date } = await searchParams;
  const [access, periods] = await Promise.all([loadAccess(), loadPeriods(date)]);
  if (!access || !periods) redirect("/dashboard");

  return <PeriodsView initial={periods} canEdit={canDo(access.permissions, "attendance.edit")} />;
}

export const Route = createFileRoute("/_workspace/attendance/periods/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(AttendancePeriodsPage, { params, search: deps }),
  component: PageOutput,
});
