import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { AttendanceTabs } from "./_components/attendance-tabs";

/** The frame of the Attendance module: only people who may see attendance get in; the tabs stay while the section changes. */
function AttendanceLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<AttendanceTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/attendance")({
  loader: () => requireModule("attendance.view"),
  component: () => (
    <AttendanceLayout>
      <Outlet />
    </AttendanceLayout>
  ),
});
