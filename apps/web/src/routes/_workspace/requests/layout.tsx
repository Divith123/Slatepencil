import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { RequestsTabs } from "./_components/requests-tabs";

/** The frame of Requests: only people who may see requests get in; the tabs stay while the queue changes. */
function RequestsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<RequestsTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/requests")({
  loader: () => requireModule("requests.view"),
  component: () => (
    <RequestsLayout>
      <Outlet />
    </RequestsLayout>
  ),
});
