import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { DuesView } from "./_components/dues/dues-view";
import { loadDues, loadFeeSummary } from "./_lib/load";
import { loadClasses } from "@/lib/directory/classes";

async function FeesPage({ searchParams }: { searchParams: Promise<{ open?: string }> }) {
  const [access, classes, summary, initial, { open }] = await Promise.all([
    loadAccess(),
    loadClasses(),
    loadFeeSummary(),
    loadDues(),
    searchParams,
  ]);
  if (!access) redirect("/dashboard");

  return (
    <DuesView
      initial={initial}
      summary={summary}
      classes={classes}
      canEdit={canDo(access.permissions, "fees.edit")}
      canDelete={canDo(access.permissions, "fees.delete")}
      initialOpenId={open}
    />
  );
}

export const Route = createFileRoute("/_workspace/fees/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(FeesPage, { params, search: deps }),
  component: PageOutput,
});
