import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

/** The frame of Report cards: only people who may see exams get in. */
function ReportcardsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/report-cards")({
  loader: () => requireModule("exams.view"),
  component: () => (
    <ReportcardsLayout>
      <Outlet />
    </ReportcardsLayout>
  ),
});
