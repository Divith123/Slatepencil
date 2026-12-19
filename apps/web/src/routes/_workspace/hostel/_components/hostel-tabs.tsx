import { IconBed, IconBuildings, IconCalendar, IconMoon } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "rooms", label: "Rooms & beds", icon: IconBuildings, href: "/hostel" },
  { id: "residents", label: "Residents", icon: IconBed, href: "/hostel/residents" },
  { id: "roll-call", label: "Tonight", icon: IconMoon, href: "/hostel/roll-call" },
  { id: "leave", label: "Leave", icon: IconCalendar, href: "/hostel/leave" },
] as const;

/** The tabs of the hostel: the rooms, who sleeps in them, tonight's roll and leave. */
export function HostelTabs() {
  return <RouteTabs label="Hostel" tabs={TABS} />;
}
