import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { CurriculumView } from "./_components/curriculum-view";
import { loadCurriculum } from "./_lib/load";

/** The syllabi of a year, each with how far it is taught. `?year=` picks another year. */
async function CurriculumPage({ searchParams }: { searchParams: Promise<{ year?: string }> }) {
  const { year } = await searchParams;
  const [, access, curriculum] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    loadCurriculum(year),
  ]);
  if (!access || !canDo(access.permissions, "curriculum.view")) redirect("/dashboard");

  return <CurriculumView curriculum={curriculum} />;
}

export const Route = createFileRoute("/_workspace/curriculum/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(CurriculumPage, { params, search: deps }),
  component: PageOutput,
});
