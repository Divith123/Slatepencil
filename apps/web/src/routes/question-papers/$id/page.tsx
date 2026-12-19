import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadPaper, requireQuestionAccess } from "../../_workspace/questions/_lib/load";
import { PaperSheet } from "../_components/paper-sheet";

/**
 * A drawn paper set out to print. `?key=1` prints it with the right answers marked, which only
 * those who write papers may ask for; for anyone else the answers are left off.
 */
async function QuestionPaperPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ key?: string; print?: string }>;
}) {
  const [, access, { id }, { key, print }] = await Promise.all([
    requireReadyWorkspace(),
    requireQuestionAccess(),
    params,
    searchParams,
  ]);
  const withKey = key === "1" && access.canEdit;
  const paper = await loadPaper(id, withKey);
  if (!paper) notFound();

  return <PaperSheet paper={paper} withKey={withKey} autoPrint={print === "1"} />;
}

export const Route = createFileRoute("/question-papers/$id/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(QuestionPaperPage, { params, search: deps }),
  component: PageOutput,
});
