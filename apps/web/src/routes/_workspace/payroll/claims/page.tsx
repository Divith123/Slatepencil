import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { ClaimsView } from "../_components/views/claims-view";
import { loadClaims } from "../_lib/load";

/** The claims page: the money owed back to the staff, decided and paid with a run. */
async function PayrollClaimsPage() {
  const [access, claims] = await Promise.all([loadAccess(), loadClaims()]);
  if (!access) redirect("/dashboard");
  if (!canDo(access.permissions, "payroll.view")) redirect("/payroll");

  return (
    <ClaimsView
      canEdit={canDo(access.permissions, "payroll.edit")}
      initialClaims={claims.claims}
      currency={claims.currency}
    />
  );
}

export const Route = createFileRoute("/_workspace/payroll/claims/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PayrollClaimsPage, { params }),
  component: PageOutput,
});
