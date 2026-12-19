import { IconBankCard, IconPencilRuler, IconSchedule, IconTask } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

/** The sections of one child's pages, each its own address. */
export function ChildTabs({ id }: { id: string }) {
  const base = `/portal/children/${encodeURIComponent(id)}`;

  return (
    <RouteTabs
      label="Child"
      tabs={[
        { id: "attendance", label: "Attendance", icon: IconTask, href: `${base}/attendance` },
        { id: "fees", label: "Fees", icon: IconBankCard, href: `${base}/fees` },
        { id: "results", label: "Results", icon: IconPencilRuler, href: `${base}/results` },
        { id: "timetable", label: "Timetable", icon: IconSchedule, href: `${base}/timetable` },
      ]}
    />
  );
}
