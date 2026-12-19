import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { TransportTabs } from "./_components/transport-tabs";

/** The frame of the Transport module: only people who may see transport get in; the tabs stay while the section changes. */
function TransportLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<TransportTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/transport")({
  loader: () => requireModule("transport.view"),
  component: () => (
    <TransportLayout>
      <Outlet />
    </TransportLayout>
  ),
});
