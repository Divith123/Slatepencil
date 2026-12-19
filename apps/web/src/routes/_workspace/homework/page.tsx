import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { HomeworkView } from "./_components/homework-view";
import { loadCounts, loadHomework, loadSubjects, requireHomeworkAccess } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";

async function HomeworkPage() {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, classes, subjects, initial, counts] = await Promise.all([
    requireReadyWorkspace(),
    requireHomeworkAccess(),
    loadClasses(),
    loadSubjects(),
    loadHomework(),
    loadCounts(),
  ]);

  return (
    <HomeworkView
      initial={initial}
      counts={counts}
      classes={classes}
      subjects={subjects}
      canEdit={access.canEdit}
      canDelete={access.canDelete}
    />
  );
}

export const Route = createFileRoute("/_workspace/homework/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HomeworkPage, { params }),
  component: PageOutput,
});
