import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { getWorkspace } from "@/lib/workspace/current";
import { LoansView } from "../_components/loans/loans-view";
import { loadLoans, loadRules } from "../_lib/load";

/** The copies with families: who has what, and when it is due back. */
async function LibraryLoansPage() {
  const [workspace, access, loans, rules] = await Promise.all([
    getWorkspace(),
    loadAccess(),
    loadLoans(),
    loadRules(),
  ]);
  if (!access || !canDo(access.permissions, "library.view")) redirect("/dashboard");

  return (
    <LoansView
      initial={loans}
      canWrite={canDo(access.permissions, "library.edit")}
      currency={workspace?.currency ?? "INR"}
      maxRenewals={rules.maxRenewals}
    />
  );
}

export const Route = createFileRoute("/_workspace/library/loans/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(LibraryLoansPage, { params }),
  component: PageOutput,
});
