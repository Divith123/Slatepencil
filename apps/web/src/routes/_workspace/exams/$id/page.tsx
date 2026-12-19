import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { ExamPage } from "./_components/exam-page";
import { requireExamsAccess } from "../_lib/load";

/** One exam on a page of its own: the marks sheet, the results and the subjects examined. */
async function ExamRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, { id }, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    requireExamsAccess(),
    params,
    searchParams,
  ]);

  return <ExamPage examId={id} canEdit={access.canEdit} initialTab={tab} />;
}

export const Route = createFileRoute("/_workspace/exams/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ExamRoute, { params, search: deps }),
  component: PageOutput,
});
