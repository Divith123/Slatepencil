import { Link } from "@/lib/nav";
import { usePathname } from "@/lib/nav";

import { TabList, type IconComponent } from "@repo/ui";

export interface RouteTab {
  id: string;
  label: string;
  icon: IconComponent;
  href: string;
}

/**
 * The sections of a module, each its own address, so a reload or a shared link lands on the same
 * one. The first tab is the module's own address; the others match by where their address begins.
 */
export function RouteTabs({ label, tabs }: { label: string; tabs: readonly RouteTab[] }) {
  const pathname = usePathname();
  const [first, ...rest] = tabs;
  const current = rest.find((tab) => pathname.startsWith(tab.href)) ?? first;

  return (
    <TabList
      aria-label={label}
      value={current?.id ?? ""}
      tabs={tabs.map((tab) => ({
        id: tab.id,
        label: tab.label,
        icon: tab.icon,
        render: <Link href={tab.href} />,
      }))}
    />
  );
}
