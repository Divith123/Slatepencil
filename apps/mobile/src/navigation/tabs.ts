import type { Href } from "expo-router";

import type { filledIcons, icons } from "@/icons";

/** One bottom destination (MOBILE-PAGES.md §3.2). */
export type Tab = {
  key: string;
  label: string;
  href: Href;
  icon: keyof typeof icons & keyof typeof filledIcons;
};

/** The School · Owner preset (§7.1). Each role will get its own once sign-in resolves it. */
export const OWNER_TABS: readonly Tab[] = [
  { key: "today", label: "Today", href: "/", icon: "home" },
  { key: "approvals", label: "Approvals", href: "/approvals", icon: "approvals" },
  { key: "insights", label: "Insights", href: "/insights", icon: "insights" },
  { key: "browse", label: "Browse", href: "/browse", icon: "browse" },
  { key: "me", label: "Me", href: "/me", icon: "me" },
];
