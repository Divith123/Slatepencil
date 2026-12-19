import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { ResultsView } from "../../../../_components/child/results-view";
import { loadResults } from "../../../../_lib/load";

async function ChildResultsPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await loadResults(id);
  if (!data) notFound();

  return <ResultsView data={data} />;
}

export const Route = createFileRoute("/portal/_shell/children/$id/results/")({
  loader: ({ params }) => loadPage(ChildResultsPage, { params }),
  component: PageOutput,
});
