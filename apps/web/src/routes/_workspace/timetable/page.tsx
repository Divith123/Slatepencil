import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { ClassesView } from "./_components/classes-view";
import { loadClassGrid, loadFirstClassGrid, loadRoomClashes, loadSetup } from "./_lib/load";
import { registersOf } from "./_lib/registers";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";

async function TimetablePage({
  searchParams,
}: {
  searchParams: Promise<{ class?: string; section?: string }>;
}) {
  const query = await searchParams;
  // The week is asked for with the lists, not after them: the class named in the address, or else
  // the first. If the page then settles on another register, the right week is fetched below.
  const [access, setup, classes, members, clashes, asked] = await Promise.all([
    loadAccess(),
    loadSetup(),
    loadClasses(),
    loadMembers(),
    loadRoomClashes(),
    query.class ? loadClassGrid(query.class, query.section ?? null) : loadFirstClassGrid(),
  ]);
  if (!access || !setup) redirect("/dashboard");

  const registers = registersOf(classes);
  const chosen =
    registers.find(
      (item) => item.classId === query.class && item.sectionId === (query.section ?? null),
    ) ?? registers[0];
  const grid =
    chosen === undefined
      ? null
      : asked?.place.classId === chosen.classId && asked.place.sectionId === chosen.sectionId
        ? asked
        : await loadClassGrid(chosen.classId, chosen.sectionId);

  return (
    <ClassesView
      setup={setup}
      registers={registers}
      members={members}
      clashes={clashes}
      initialKey={chosen?.key ?? null}
      initialEntries={grid?.entries ?? []}
      canEdit={canDo(access.permissions, "timetable.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/timetable/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(TimetablePage, { params, search: deps }),
  component: PageOutput,
});
