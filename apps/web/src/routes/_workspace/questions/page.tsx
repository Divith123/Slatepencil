import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { QuestionsView } from "./_components/bank/questions-view";
import { loadQuestions, loadSubjects, loadTags, requireQuestionAccess } from "./_lib/load";

/** The question bank: every question, with what is ready to draw and what waits for review. */
async function QuestionsPage() {
  const [, access, subjects, tags, initial] = await Promise.all([
    requireReadyWorkspace(),
    requireQuestionAccess(),
    loadSubjects(),
    loadTags(),
    loadQuestions(),
  ]);

  return (
    <QuestionsView initial={initial} subjects={subjects} tags={tags} canEdit={access.canEdit} />
  );
}

export const Route = createFileRoute("/_workspace/questions/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(QuestionsPage, { params }),
  component: PageOutput,
});
