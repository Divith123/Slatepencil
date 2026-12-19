import { IconBook, IconFile, IconSettings } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "books", label: "Books", icon: IconBook, href: "/library" },
  { id: "loans", label: "Loans", icon: IconFile, href: "/library/loans" },
  { id: "rules", label: "Rules", icon: IconSettings, href: "/library/rules" },
] as const;

/** The tabs of the library: the catalogue, the copies out and how the library lends. */
export function LibraryTabs() {
  return <RouteTabs label="Library" tabs={TABS} />;
}
