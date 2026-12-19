import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { AdjustmentsView } from "../_components/adjustments-view";
import { loadAdjustments } from "../_lib/load";

async function AccountingAdjustmentsPage() {
  const [access, initial] = await Promise.all([loadAccess(), loadAdjustments()]);
  if (!access) redirect("/dashboard");

  return <AdjustmentsView initial={initial} />;
}

export const Route = createFileRoute("/_workspace/accounting/adjustments/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(AccountingAdjustmentsPage, { params }),
  component: PageOutput,
});
