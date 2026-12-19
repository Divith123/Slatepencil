import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { StructuresView } from "../_components/views/structures-view";
import { loadStructures } from "../_lib/load";

/** The salaries page: what each person is paid now, and the versions behind it. */
async function PayrollStructuresPage() {
  const [access, salaries] = await Promise.all([loadAccess(), loadStructures()]);
  if (!access) redirect("/dashboard");
  if (!canDo(access.permissions, "payroll.view")) redirect("/payroll");

  return (
    <StructuresView
      canEdit={canDo(access.permissions, "payroll.edit")}
      initialStaff={salaries.staff}
      currency={salaries.currency}
    />
  );
}

export const Route = createFileRoute("/_workspace/payroll/structures/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PayrollStructuresPage, { params }),
  component: PageOutput,
});
