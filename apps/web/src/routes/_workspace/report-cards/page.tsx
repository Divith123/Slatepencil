import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadYears, requireExamsAccess } from "../exams/_lib/load";
import { ReportCardsView } from "./_components/report-cards-view";
import { loadOverview } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";

/** A group's report cards: its students' results across the exams, what is written, and what is shared. */
async function ReportCardsPage({
  searchParams,
}: {
  searchParams: Promise<{ class?: string; year?: string; term?: string }>;
}) {
  const params = await searchParams;
  // The overview is asked for with the lists: the class and year named in the address, or else the
  // first class and the running year, which the server works out. If the page then settles on a
  // different class, the right overview is fetched below.
  const [, access, classes, years, asked] = await Promise.all([
    requireReadyWorkspace(),
    requireExamsAccess(),
    loadClasses(),
    loadYears(),
    loadOverview(params.class, { yearId: params.year ?? "", termId: params.term ?? "" }),
  ]);
  const classId = classes.find((item) => item.id === params.class)?.id ?? classes[0]?.id ?? "";
  const scope = { yearId: params.year ?? years.currentId ?? "", termId: params.term ?? "" };
  const initial =
    classId === "" ? null : asked?.classId === classId ? asked : await loadOverview(classId, scope);

  return (
    <ReportCardsView
      classes={classes}
      years={years}
      initial={{ classId, scope, overview: initial }}
      canEdit={access.canEdit}
    />
  );
}

export const Route = createFileRoute("/_workspace/report-cards/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ReportCardsPage, { params, search: deps }),
  component: PageOutput,
});
