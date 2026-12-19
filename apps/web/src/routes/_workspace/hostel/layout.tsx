import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { HostelTabs } from "./_components/hostel-tabs";

/** The frame of the Hostel: only people who may see it get in; the tabs stay while the section changes. */
function HostelLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<HostelTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/hostel")({
  loader: () => requireModule("hostel.view"),
  component: () => (
    <HostelLayout>
      <Outlet />
    </HostelLayout>
  ),
});
