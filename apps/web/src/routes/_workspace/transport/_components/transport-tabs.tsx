import { IconBus, IconRoute, IconUsers } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "routes", label: "Routes", icon: IconRoute, href: "/transport" },
  { id: "roster", label: "Today", icon: IconUsers, href: "/transport/roster" },
  { id: "vehicles", label: "Vehicles", icon: IconBus, href: "/transport/vehicles" },
] as const;

/** The tabs of Transport: the roads, today's roll and the fleet. */
export function TransportTabs() {
  return <RouteTabs label="Transport" tabs={TABS} />;
}
