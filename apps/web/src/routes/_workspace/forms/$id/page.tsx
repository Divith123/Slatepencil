import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { FormPage } from "../_components/form/form-page";
import { loadForm, openModule } from "../_lib/load";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";

/** One form on a page of its own: its questions and settings, who it went to, and what they answered. */
async function FormRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const [access, { id }, { tab }] = await Promise.all([openModule(), params, searchParams]);
  const form = await loadForm(id);
  if (!form) notFound();

  const [classes, members] = form.canManage
    ? await Promise.all([loadClasses(), loadMembers()])
    : [[], []];

  return (
    <FormPage
      initial={form}
      classes={classes}
      members={members}
      initialTab={tab}
      canErase={access.canErase}
    />
  );
}

export const Route = createFileRoute("/_workspace/forms/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(FormRoute, { params, search: deps }),
  component: PageOutput,
});
