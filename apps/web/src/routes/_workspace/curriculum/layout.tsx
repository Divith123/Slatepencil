import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

/** The frame of the curriculum: only people who may see it get in. */
function CurriculumLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/curriculum")({
  loader: () => requireModule("curriculum.view"),
  component: () => (
    <CurriculumLayout>
      <Outlet />
    </CurriculumLayout>
  ),
});
