import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { TeachersView } from "./_components/teachers-view";
import { loadSetup, loadTeacherGrid, loadTeachers } from "../_lib/load";

async function TimetableTeachersPage({
  searchParams,
}: {
  searchParams: Promise<{ teacher?: string }>;
}) {
  const [access, setup, teachers, query] = await Promise.all([
    loadAccess(),
    loadSetup(),
    loadTeachers(),
    searchParams,
  ]);
  if (!access || !setup) redirect("/dashboard");

  // Without a choice, open on the first person who teaches anything.
  const chosen =
    teachers.find((item) => item.id === query.teacher) ??
    teachers.find((item) => item.lessons > 0) ??
    teachers[0];
  const grid = chosen ? await loadTeacherGrid(chosen.id) : null;

  return (
    <TeachersView
      setup={setup}
      teachers={teachers}
      initialId={chosen?.id ?? null}
      initialEntries={grid?.entries ?? []}
    />
  );
}

export const Route = createFileRoute("/_workspace/timetable/teachers/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(TimetableTeachersPage, { params, search: deps }),
  component: PageOutput,
});
