import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { proposedDay } from "@/lib/time/day-plan";
import { getWorkspace } from "@/lib/workspace/current";
import { PeriodsView } from "./_components/periods-view";
import { loadSetup } from "../_lib/load";

async function TimetablePeriodsPage() {
  const [access, setup, workspace] = await Promise.all([loadAccess(), loadSetup(), getWorkspace()]);
  if (!access || !setup) redirect("/dashboard");

  // The day to start from is the one the institution said it keeps, fitted to its kind.
  const day = proposedDay(
    String(workspace?.type ?? ""),
    String(workspace?.institutionKind ?? ""),
    String(workspace?.countryCode ?? ""),
    { startTime: String(workspace?.startTime ?? ""), endTime: String(workspace?.endTime ?? "") },
  );
  return (
    <PeriodsView
      initial={setup.periods}
      day={day}
      canEdit={canDo(access.permissions, "timetable.edit")}
      canDelete={canDo(access.permissions, "timetable.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/timetable/periods/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(TimetablePeriodsPage, { params }),
  component: PageOutput,
});
