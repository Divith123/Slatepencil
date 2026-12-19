import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

/** The frame of Exams: only people who may see exams get in. */
function ExamsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/exams")({
  loader: () => requireModule("exams.view"),
  component: () => (
    <ExamsLayout>
      <Outlet />
    </ExamsLayout>
  ),
});
