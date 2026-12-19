import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { NoticesView } from "./_components/notices-view";
import { loadNotices } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";

async function NoticesPage({ searchParams }: { searchParams: Promise<{ open?: string }> }) {
  const [access, classes, initial, { open }] = await Promise.all([
    loadAccess(),
    loadClasses(),
    loadNotices(),
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "communication.view")) redirect("/dashboard");

  return (
    <NoticesView
      initial={initial}
      classes={classes}
      canWrite={canDo(access.permissions, "communication.edit")}
      initialOpenId={open}
    />
  );
}

export const Route = createFileRoute("/_workspace/notices/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(NoticesPage, { params, search: deps }),
  component: PageOutput,
});
