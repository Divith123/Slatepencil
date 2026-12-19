import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { ExamsView } from "./_components/exams-view";
import { loadExams, loadYears, requireExamsAccess } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";

async function ExamsPage() {
  // The readiness check only decides where to send the person; the data does not wait for it.
  // The list asks for the running year by name, so it does not wait to learn that year's id.
  const [, access, classes, years, initial] = await Promise.all([
    requireReadyWorkspace(),
    requireExamsAccess(),
    loadClasses(),
    loadYears(),
    loadExams("current"),
  ]);

  return <ExamsView initial={initial} classes={classes} years={years} {...access} />;
}

export const Route = createFileRoute("/_workspace/exams/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(ExamsPage, { params }),
  component: PageOutput,
});
