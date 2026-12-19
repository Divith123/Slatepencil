import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound, redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadSyllabus } from "../_lib/load";
import { SyllabusPage } from "./_components/syllabus-page";

/** One syllabus on a page of its own: progress by section, the plan, and its versions. */
async function SyllabusRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const [, access, { id }, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    params,
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "curriculum.view")) redirect("/dashboard");
  const syllabus = await loadSyllabus(id);
  if (!syllabus) notFound();

  return <SyllabusPage initial={syllabus} initialTab={tab} />;
}

export const Route = createFileRoute("/_workspace/curriculum/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(SyllabusRoute, { params, search: deps }),
  component: PageOutput,
});
