import { IconGift, IconUserStar } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "applications", label: "Applications", icon: IconUserStar, href: "/scholarships" },
  { id: "schemes", label: "Schemes", icon: IconGift, href: "/scholarships/schemes" },
] as const;

export function ScholarshipsTabs() {
  return <RouteTabs label="Scholarships" tabs={TABS} />;
}
