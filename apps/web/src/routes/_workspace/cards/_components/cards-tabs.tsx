import { IconClock, IconIdCard, IconKey, IconListCheck, IconSquareRoundedCheck } from "@repo/ui";

import { RouteTabs, type RouteTab } from "@/routes/_components/layout/module/route-tabs";
import { useCanCheck } from "@/lib/auth/access";

const TABS: readonly (RouteTab & { needs: string })[] = [
  { id: "cards", label: "Cards", icon: IconIdCard, href: "/cards", needs: "cards.view" },
  {
    id: "scan",
    label: "Scan",
    icon: IconSquareRoundedCheck,
    href: "/cards/scan",
    needs: "scans.edit",
  },
  { id: "scans", label: "Scans", icon: IconListCheck, href: "/cards/scans", needs: "scans.view" },
  {
    id: "setup",
    label: "Doors & templates",
    icon: IconKey,
    href: "/cards/setup",
    needs: "cards.view",
  },
  { id: "log", label: "Log", icon: IconClock, href: "/cards/log", needs: "cards.view" },
];

/** The tabs of the cards: managing them is for the front office, scanning is for whoever is at a door. */
export function CardsTabs() {
  const can = useCanCheck();
  return <RouteTabs label="ID cards" tabs={TABS.filter((tab) => can(tab.needs))} />;
}
