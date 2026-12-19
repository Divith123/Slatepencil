import { IconBook, IconRefresh } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "journal", label: "Journal", icon: IconBook, href: "/accounting" },
  { id: "adjustments", label: "Adjustments", icon: IconRefresh, href: "/accounting/adjustments" },
] as const;

export function AccountingTabs() {
  return <RouteTabs label="Accounting" tabs={TABS} />;
}
