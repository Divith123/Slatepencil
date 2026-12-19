import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { getWorkspace } from "@/lib/workspace/current";
import { RulesView } from "../_components/rules-view";
import { loadRules } from "../_lib/load";

/** How the library lends: days out, the late fine, books at once and renewals. */
async function LibraryRulesPage() {
  const [workspace, access, rules] = await Promise.all([getWorkspace(), loadAccess(), loadRules()]);
  if (!access || !canDo(access.permissions, "library.view")) redirect("/dashboard");

  return (
    <RulesView
      initial={rules}
      currency={workspace?.currency ?? "INR"}
      canWrite={canDo(access.permissions, "library.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/library/rules/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(LibraryRulesPage, { params }),
  component: PageOutput,
});
