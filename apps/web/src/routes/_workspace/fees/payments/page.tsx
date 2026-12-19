import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { PaymentsView } from "./_components/payments-view";
import { loadPayments, loadReconciliation } from "../_lib/load";

async function PaymentsPage() {
  const [access, initial, reconciliation] = await Promise.all([
    loadAccess(),
    loadPayments(),
    loadReconciliation(),
  ]);
  if (!access) redirect("/dashboard");

  return (
    <PaymentsView
      initial={initial}
      reconciliation={reconciliation}
      memberId={access.memberId}
      canEdit={canDo(access.permissions, "fees.edit")}
      canDelete={canDo(access.permissions, "fees.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/fees/payments/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PaymentsPage, { params }),
  component: PageOutput,
});
