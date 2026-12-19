import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { ScholarshipsTabs } from "./_components/scholarships-tabs";

/** The frame of scholarships: only people who may see them get in. */
function ScholarshipsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<ScholarshipsTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/scholarships")({
  loader: () => requireModule("scholarships.view"),
  component: () => (
    <ScholarshipsLayout>
      <Outlet />
    </ScholarshipsLayout>
  ),
});
