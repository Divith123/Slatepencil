import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { nowIn } from "@/lib/time/dates";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { CalendarView } from "./_components/calendar-view";
import { monthGrid } from "./_lib/dates";
import { loadRange } from "./_lib/load";

/** A month to open on, from `?month=YYYY-MM`, when it is a real one. */
const monthOf = (value: string | undefined) =>
  value && /^\d{4}-(0[1-9]|1[0-2])$/.test(value) ? `${value}-01` : undefined;

async function CalendarPage({ searchParams }: { searchParams: Promise<{ month?: string }> }) {
  const [{ workspace }, access, { month }] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "calendar.view")) redirect("/dashboard");

  const { today } = nowIn(workspace.timezone);
  const anchor = monthOf(month) ?? today;
  const grid = monthGrid(anchor);
  const initial = await loadRange(grid.from, grid.to);

  return <CalendarView initial={initial} anchor={anchor} today={today} />;
}

export const Route = createFileRoute("/_workspace/calendar/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(CalendarPage, { params, search: deps }),
  component: PageOutput,
});
