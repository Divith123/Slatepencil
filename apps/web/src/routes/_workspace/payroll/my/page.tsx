import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { MyView } from "../_components/views/my-view";
import { loadMyPayroll } from "../_lib/load";

/** What the signed-in member of staff sees of their own pay, and nobody else's. */
async function MyPayrollPage() {
  const [access, mine] = await Promise.all([loadAccess(), loadMyPayroll()]);
  if (!access || !mine) redirect("/dashboard");
  if (canDo(access.permissions, "payroll.view")) {
    // The office reaches this page from its own tab; everyone else lands here from /payroll.
    return <MyView initial={mine} today={mine.today} />;
  }
  redirect("/payroll");
}

export const Route = createFileRoute("/_workspace/payroll/my/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(MyPayrollPage, { params }),
  component: PageOutput,
});
