import {
  IconForkKnife,
  IconHeartHand,
  IconLayoutList,
  IconListCheck,
  IconReceipt,
  IconClock,
  IconTicket,
  IconWallet,
} from "@repo/ui";

import { RouteTabs, type RouteTab } from "@/routes/_components/layout/module/route-tabs";
import { useCanCheck } from "@/lib/auth/access";
import { useTerms } from "@/lib/institution/terms-context";

const TABS: readonly (RouteTab & { needs?: string })[] = [
  { id: "counter", label: "Counter", icon: IconForkKnife, href: "/canteen" },
  { id: "orders", label: "Orders", icon: IconReceipt, href: "/canteen/orders" },
  { id: "wallets", label: "Wallets", icon: IconWallet, href: "/canteen/wallets" },
  { id: "plans", label: "Meal plans", icon: IconTicket, href: "/canteen/plans" },
  { id: "menu", label: "Menu", icon: IconLayoutList, href: "/canteen/menu", needs: "menus.view" },
  { id: "diets", label: "Diets", icon: IconHeartHand, href: "/canteen/diets", needs: "diets.view" },
  {
    id: "books",
    label: "Day book",
    icon: IconListCheck,
    href: "/canteen/books",
    needs: "wallets.view",
  },
  { id: "log", label: "Log", icon: IconClock, href: "/canteen/log", needs: "wallets.view" },
];

/**
 * The tabs of the canteen. The ones that handle prices, other people's money or what someone must
 * not eat are only there for the people who hold them, and each page refuses everyone else too.
 */
export function CanteenTabs() {
  const can = useCanCheck();
  const terms = useTerms();
  const tabs = TABS.filter((tab) => tab.needs === undefined || can(tab.needs));
  return <RouteTabs label={terms.modules.meals} tabs={tabs} />;
}
