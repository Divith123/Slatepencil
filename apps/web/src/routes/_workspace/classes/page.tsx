import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { ClassesView } from "./_components/classes-view";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";

async function ClassesPage({ searchParams }: { searchParams: Promise<{ open?: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, access, classes, members, { open }] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    loadClasses(),
    loadMembers(),
    searchParams,
  ]);
  if (!access) redirect("/dashboard");

  return (
    <ClassesView
      initial={classes}
      members={members}
      canManage={canDo(access.permissions, "settings.workspace")}
      initialOpenId={open}
    />
  );
}

export const Route = createFileRoute("/_workspace/classes/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ClassesPage, { params, search: deps }),
  component: PageOutput,
});
