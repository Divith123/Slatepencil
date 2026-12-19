import { IconClock, IconDoor, IconKey, IconShield, IconTicket, IconUsers } from "@repo/ui";

import { RouteTabs, type RouteTab } from "@/routes/_components/layout/module/route-tabs";
import { useCan } from "@/lib/auth/access";

const TABS: readonly (RouteTab & { needs?: string })[] = [
  { id: "today", label: "Today", icon: IconDoor, href: "/gate" },
  { id: "visitors", label: "Visitors", icon: IconUsers, href: "/gate/visitors" },
  { id: "appointments", label: "Planned visits", icon: IconTicket, href: "/gate/appointments" },
  { id: "holds", label: "Handovers", icon: IconShield, href: "/gate/holds" },
  { id: "log", label: "Log", icon: IconClock, href: "/gate/log" },
  {
    id: "pickups",
    label: "Who may collect",
    icon: IconKey,
    href: "/gate/pickups",
    needs: "pickups.view",
  },
];

/**
 * The tabs of the gate. "Who may collect" is the safeguarding half: it is only there for the
 * people who manage it, and the page itself refuses everyone else too.
 */
export function GateTabs() {
  const canSeePickups = useCan("pickups.view");
  const tabs = TABS.filter((tab) => tab.needs === undefined || canSeePickups);
  return <RouteTabs label="Gate" tabs={tabs} />;
}
