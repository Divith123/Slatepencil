import { IconCalendar, IconChartBar, IconTask } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "registers", label: "Registers", icon: IconTask, href: "/attendance" },
  { id: "lessons", label: "Lessons", icon: IconCalendar, href: "/attendance/periods" },
  { id: "reports", label: "Reports", icon: IconChartBar, href: "/attendance/reports" },
] as const;

export function AttendanceTabs() {
  return <RouteTabs label="Attendance" tabs={TABS} />;
}
