import { IconBankCard, IconLayers, IconReceipt } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "dues", label: "Dues", icon: IconBankCard, href: "/fees" },
  { id: "payments", label: "Payments", icon: IconReceipt, href: "/fees/payments" },
  { id: "structure", label: "Fee structure", icon: IconLayers, href: "/fees/structure" },
] as const;

export function FeesTabs() {
  return <RouteTabs label="Fees" tabs={TABS} />;
}
