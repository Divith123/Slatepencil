import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { QuestionPage } from "../_components/question/question-page";
import { loadQuestion, openRecord } from "../_lib/load";

/** One question on a page of its own: the question, its versions, its history and where it was used. */
async function QuestionRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const { access, id, tab } = await openRecord(params, searchParams);
  const question = await loadQuestion(id);
  if (!question) notFound();

  return (
    <QuestionPage
      initial={question}
      initialTab={tab}
      canEdit={access.canEdit}
      canOversee={access.canOversee}
    />
  );
}

export const Route = createFileRoute("/_workspace/questions/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(QuestionRoute, { params, search: deps }),
  component: PageOutput,
});
