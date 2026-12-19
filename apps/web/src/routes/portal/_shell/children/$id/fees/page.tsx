import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { FeesView } from "../../../../_components/child/fees-view";
import { loadFees } from "../../../../_lib/load";

async function ChildFeesPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await loadFees(id);
  if (!data) notFound();

  return <FeesView data={data} />;
}

export const Route = createFileRoute("/portal/_shell/children/$id/fees/")({
  loader: ({ params }) => loadPage(ChildFeesPage, { params }),
  component: PageOutput,
});
