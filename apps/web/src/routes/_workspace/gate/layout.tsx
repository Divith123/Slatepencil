import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { GateTabs } from "./_components/gate-tabs";

/** The frame of the gate: only people who may see it get in; the tabs stay while the section changes. */
function GateLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<GateTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/gate")({
  loader: () => requireModule("gate.view"),
  component: () => (
    <GateLayout>
      <Outlet />
    </GateLayout>
  ),
});
