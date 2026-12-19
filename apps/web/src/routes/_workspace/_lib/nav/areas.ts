import {
  IconCalendar,
  IconChartBar,
  IconHome,
  IconLayoutDashboard,
  IconListCheck,
  IconSparkles,
} from "@repo/ui";

import type { InstitutionType } from "@/lib/institution";

import { ADMIN_AREA } from "./areas/admin";
import { CAMPUS_AREA } from "./areas/campus";
import { ENGAGE_AREA } from "./areas/engage";
import { FINANCE_AREA } from "./areas/finance";
import { LEARN_AREA } from "./areas/learn";
import { PEOPLE_AREA } from "./areas/people";
import type { AreaId, NavArea, NavEntry } from "./types";

/**
 * The navigation catalogue (master spec 5, 12.1): every destination Slatepencil will have, grouped by who
 * uses it and when. The roadmap's 53 modules are traced through `modules`, not made into 53 rows
 * (law 1); areas.test.ts checks that each appears once. What a person sees is decided by
 * `visibleSections`, never by reading this list directly.
 * FUTURE(spec 4.2, 11.4): the spec keeps planned modules out of the daily panel and lists them only
 * in the Roadmap. The panel keeps its "Soon" rows for the people who plan, at the product owner's
 * request; set `planned` to false in `useNavWho` to follow the spec exactly.
 * Recent pages live in the search (recent-pages.ts) and a Today sits on the phone's home. FUTURE(spec
 * 4.1): Favorites, a Today on wide screens and a quick-create menu sit beside this list; Favorites
 * and Recents need a per-person store on the server to follow the person across devices, and
 * quick-create needs the actions' permissions (spec 11.5).
 * FUTURE(spec 7.1): the 19 persona presets are examples of what the evaluator should produce for a
 * role. The API has six built-in roles and no custom ones yet, so they cannot be reproduced; the
 * `permission` on each row is what narrows the menu today.
 */

/** The area people land in, and the fallback whenever a path matches no module. */
export const HOME_AREA: NavArea = {
  id: "home",
  label: "Home",
  icon: IconHome,
  sections: [
    {
      title: "Overview",
      entries: [
        { id: "home.dashboard", label: "Dashboard", icon: IconLayoutDashboard, href: "/dashboard" },
        {
          // FUTURE(spec 11.1 `Today`): fold this queue into a Today view with quick shortcuts.
          id: "home.tasks",
          label: "My tasks",
          icon: IconListCheck,
          href: "/my-tasks",
        },
        {
          id: "home.calendar",
          label: "Calendar",
          icon: IconCalendar,
          href: "/calendar",
          modules: [46],
          permission: "calendar.view",
        },
        { id: "home.insights", label: "Insights", icon: IconChartBar, modules: [42] },
      ],
    },
  ],
};

export const NAV_AREAS: readonly NavArea[] = [
  HOME_AREA,
  PEOPLE_AREA,
  LEARN_AREA,
  FINANCE_AREA,
  CAMPUS_AREA,
  ENGAGE_AREA,
  ADMIN_AREA,
];

/** The areas on the rail. Settings is not one of them: the foot of the panel opens it. */
export const RAIL_AREAS: readonly NavArea[] = NAV_AREAS.filter((area) => area.id !== ADMIN_AREA.id);

/** The AI assistant: its panel is the chat list, not a list of modules. Roadmap module 43. */
export const AI_AREA = {
  id: "ai",
  label: "AI",
  icon: IconSparkles,
  modules: [43],
} as const;

/**
 * Modules 52 and 53 are the vendor's own tools, run from a separate operator console. They are
 * counted so the roadmap stays whole, but they never appear in an institution's navigation.
 * FUTURE(spec 4.1, 5.6): the provider console is its own sign-in and address, with the rows in spec 5.6.
 */
export const VENDOR_ONLY_MODULES: readonly number[] = [52, 53];

/** What an area is called on the rail for this kind of institution. */
export function areaLabel(area: NavArea, type: InstitutionType): string {
  return area.labelByType?.[type] ?? area.label;
}

export const entryMatches = (
  entry: Pick<NavEntry, "href" | "alsoMatches">,
  pathname: string,
): boolean =>
  entry.href !== undefined &&
  [entry.href, ...(entry.alsoMatches ?? [])].some((prefix) => pathname.startsWith(prefix));

/** The area a path belongs to: AI and settings by prefix, then the area that holds a matching module. */
export function areaForPath(pathname: string): AreaId {
  if (pathname.startsWith("/ai")) return "ai";
  if (pathname.startsWith("/settings")) return "admin";
  const found = NAV_AREAS.find((area) =>
    area.sections.some((section) => section.entries.some((entry) => entryMatches(entry, pathname))),
  );
  return found?.id ?? HOME_AREA.id;
}
