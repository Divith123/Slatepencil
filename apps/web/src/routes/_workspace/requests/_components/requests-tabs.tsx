import { IconInbox, IconLayoutList, IconSend, IconSettings } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "inbox", label: "Inbox", icon: IconInbox, href: "/requests" },
  { id: "all", label: "All requests", icon: IconLayoutList, href: "/requests/all" },
  { id: "mine", label: "Raised by me", icon: IconSend, href: "/requests/mine" },
  { id: "types", label: "Types", icon: IconSettings, href: "/requests/types" },
] as const;

/** The queues of the request desk, and how each type of request is routed. */
export function RequestsTabs() {
  return <RouteTabs label="Requests" tabs={TABS} />;
}
