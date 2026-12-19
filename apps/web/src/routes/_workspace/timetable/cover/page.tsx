import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { loadCoverDay, loadSetup } from "../_lib/load";
import { CoverView } from "./_components/cover-view";
import { loadMembers } from "@/lib/directory/members";

/** Cover for the lessons of one date, today unless the address names another. */
async function TimetableCoverPage({ searchParams }: { searchParams: Promise<{ date?: string }> }) {
  const { date } = await searchParams;
  const [access, setup, members, day] = await Promise.all([
    loadAccess(),
    loadSetup(),
    loadMembers(),
    loadCoverDay(date),
  ]);
  if (!access || !setup) redirect("/dashboard");
  const shown = day ?? (date ? await loadCoverDay() : null);
  if (!shown) redirect("/timetable");

  return (
    <CoverView
      setup={setup}
      members={members}
      initial={shown}
      canEdit={canDo(access.permissions, "timetable.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/timetable/cover/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(TimetableCoverPage, { params, search: deps }),
  component: PageOutput,
});
