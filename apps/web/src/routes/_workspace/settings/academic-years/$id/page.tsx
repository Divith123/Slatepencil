import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { YearPage } from "../_components/year/year-page";
import { loadYear, loadYears } from "../_lib/load";
import { requireWorkspaceSettings } from "../../_lib/route";

/** One academic year: its dates, terms and closing. */
async function AcademicYearRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const [, , { id }, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    requireWorkspaceSettings(),
    params,
    searchParams,
  ]);
  const [year, years] = await Promise.all([loadYear(id), loadYears()]);
  if (!year) notFound();

  return (
    <YearPage
      initial={year}
      hasCurrent={years.some((item) => item.status === "current")}
      initialTab={tab}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/academic-years/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(AcademicYearRoute, { params, search: deps }),
  component: PageOutput,
});
