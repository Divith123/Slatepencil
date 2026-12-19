import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { ReportView } from "../_components/reports/report-view";
import { loadReport } from "../_lib/load";
import { loadClasses } from "@/lib/directory/classes";

async function AttendanceReportPage() {
  const [access, classes, initial] = await Promise.all([loadAccess(), loadClasses(), loadReport()]);
  if (!access) redirect("/dashboard");

  return <ReportView initial={initial} classes={classes} />;
}

export const Route = createFileRoute("/_workspace/attendance/reports/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(AttendanceReportPage, { params }),
  component: PageOutput,
});
