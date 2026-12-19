import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { loadLayout, PageOutput } from "@/lib/route/page";
import type { ReactNode } from "react";

import { PayrollTabs } from "./_components/payroll-tabs";

/**
 * The frame of the Payroll module. The office tabs show only for people who hold the payroll
 * permission; everyone else signs in to their own pay alone, which needs no gate.
 */
async function PayrollLayout({ children }: { children: ReactNode }) {
  const access = await loadAccess();
  const office = access !== null && canDo(access.permissions, "payroll.view");
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      {office ? <PayrollTabs /> : null}
      {children}
    </div>
  );
}

export const Route = createFileRoute("/_workspace/payroll")({
  loader: ({ params }) => loadLayout(PayrollLayout, { params }),
  component: PageOutput,
});
