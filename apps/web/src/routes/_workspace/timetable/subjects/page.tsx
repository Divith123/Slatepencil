import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { SubjectsView } from "./_components/subjects-view";
import { loadSetup } from "../_lib/load";

async function TimetableSubjectsPage() {
  const [access, setup] = await Promise.all([loadAccess(), loadSetup()]);
  if (!access || !setup) redirect("/dashboard");

  return (
    <SubjectsView
      initial={setup.subjects}
      canEdit={canDo(access.permissions, "timetable.edit")}
      canDelete={canDo(access.permissions, "timetable.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/timetable/subjects/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(TimetableSubjectsPage, { params }),
  component: PageOutput,
});
