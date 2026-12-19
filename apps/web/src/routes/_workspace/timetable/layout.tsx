import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { TimetableTabs } from "./_components/timetable-tabs";

/** The frame of the Timetable module: only people who may see the timetable get in; the tabs stay while the section changes. */
function TimetableLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<TimetableTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/timetable")({
  loader: () => requireModule("timetable.view"),
  component: () => (
    <TimetableLayout>
      <Outlet />
    </TimetableLayout>
  ),
});
