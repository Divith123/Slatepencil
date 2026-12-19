import { IconClock, IconSchedule, IconTag, IconUserPlus, IconUsers } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";
import { useTerms } from "@/lib/institution/terms-context";

export function TimetableTabs() {
  const terms = useTerms();
  return (
    <RouteTabs
      label="Timetable"
      tabs={[
        { id: "classes", label: terms.group.many, icon: IconSchedule, href: "/timetable" },
        { id: "teachers", label: terms.staff.many, icon: IconUsers, href: "/timetable/teachers" },
        { id: "cover", label: "Cover", icon: IconUserPlus, href: "/timetable/cover" },
        { id: "periods", label: terms.period.many, icon: IconClock, href: "/timetable/periods" },
        { id: "subjects", label: terms.subject.many, icon: IconTag, href: "/timetable/subjects" },
      ]}
    />
  );
}
