import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

/** The frame of Homework: only people who may see assignments get in. */
function HomeworkLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/homework")({
  loader: () => requireModule("homework.view"),
  component: () => (
    <HomeworkLayout>
      <Outlet />
    </HomeworkLayout>
  ),
});
