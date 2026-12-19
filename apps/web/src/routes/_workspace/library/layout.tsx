import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { LibraryTabs } from "./_components/library-tabs";

/** The frame of the Library module: only people who may see the library get in; the tabs stay while the section changes. */
function LibraryLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<LibraryTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/library")({
  loader: () => requireModule("library.view"),
  component: () => (
    <LibraryLayout>
      <Outlet />
    </LibraryLayout>
  ),
});
