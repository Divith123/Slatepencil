import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

/** The frame of forms and surveys: only people who may see them get in. */
function FormsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/forms")({
  loader: () => requireModule("forms.view"),
  component: () => (
    <FormsLayout>
      <Outlet />
    </FormsLayout>
  ),
});
