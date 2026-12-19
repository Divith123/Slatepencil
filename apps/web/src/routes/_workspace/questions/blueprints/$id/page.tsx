import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { BlueprintPage } from "../../_components/blueprints/blueprint-page";
import { loadBlueprint, loadBlueprintPapers, loadTags, openRecord } from "../../_lib/load";

/** One blueprint on a page of its own: its rules, and the papers drawn from it. */
async function BlueprintRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const { access, id, tab } = await openRecord(params, searchParams);
  const [blueprint, papers] = await Promise.all([loadBlueprint(id), loadBlueprintPapers(id)]);
  if (!blueprint) notFound();
  const tags = await loadTags(blueprint.subjectId);

  return (
    <BlueprintPage
      initial={blueprint}
      papers={papers}
      tags={tags}
      initialTab={tab}
      canEdit={access.canEdit}
      canOversee={access.canOversee}
    />
  );
}

export const Route = createFileRoute("/_workspace/questions/blueprints/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(BlueprintRoute, { params, search: deps }),
  component: PageOutput,
});
