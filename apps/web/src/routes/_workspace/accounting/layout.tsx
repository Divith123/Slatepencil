import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { AccountingTabs } from "./_components/accounting-tabs";

/** The frame of the Accounting module: only people who may see the books get in. */
function AccountingLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<AccountingTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/accounting")({
  loader: () => requireModule("accounting.view"),
  component: () => (
    <AccountingLayout>
      <Outlet />
    </AccountingLayout>
  ),
});
