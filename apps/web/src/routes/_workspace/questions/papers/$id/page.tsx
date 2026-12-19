import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { PaperPage } from "../../_components/papers/paper-page";
import { loadPaper, openRecord } from "../../_lib/load";

/** One drawn paper on a page of its own, with its answer key for those who write papers. */
async function PaperRoute({ params }: { params: Promise<{ id: string }> }) {
  const { access, id } = await openRecord(params, Promise.resolve({}));
  const paper = await loadPaper(id, access.canEdit);
  if (!paper) notFound();

  return <PaperPage paper={paper} canKnowKey={access.canEdit} />;
}

export const Route = createFileRoute("/_workspace/questions/papers/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PaperRoute, { params }),
  component: PageOutput,
});
