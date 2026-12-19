import { useEffect, useState, useSyncExternalStore } from "react";
import { usePathname, useRouter } from "@/lib/nav";

import { CommandPalette, IconComment, type CommandPaletteGroup } from "@repo/ui";

import { readStored, subscribeToStore, writeStored } from "@/lib/browser/local-store";

import {
  pageAt,
  parseRecentPages,
  recentDestinations,
  recentPagesKey,
  withRecentPage,
} from "../_lib/nav/search/recent-pages";
import { planningDestinations, searchDestinations } from "../_lib/nav/search/search-items";
import { useNavWho } from "../_lib/nav/visibility/use-visible-sections";
import { RoadmapDialog } from "./roadmap-dialog";

/**
 * Search over the pages of the workspace (master spec 11.2): the same pages the sidebar offers this
 * person, in the institution's own words, the pages they opened last, and for those who plan, the
 * modules still to come. The recent pages stay on this device, as ids, and are checked against what
 * the person may open each time the search is built.
 * FUTURE(spec 11.2): help articles, the person's recent items and record search (names and IDs
 * within the person's scope) wait for a per-person store and a search API. Restricted records
 * (health, safeguarding, payroll) must never be indexed for a generic search or previewed in a
 * result.
 */
export function GlobalSearch({
  open,
  onOpenChange,
  userId,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  userId: string;
}) {
  const router = useRouter();
  const pathname = usePathname();
  const who = useNavWho();
  const [roadmapOpen, setRoadmapOpen] = useState(false);

  const pages = searchDestinations(who);
  const planning = planningDestinations(who);

  const key = recentPagesKey(userId);
  const stored = useSyncExternalStore(
    subscribeToStore,
    () => readStored(key),
    () => null,
  );
  const currentId = pageAt(pages, pathname)?.id;
  useEffect(() => {
    if (currentId === undefined) return;
    const known = parseRecentPages(readStored(key));
    if (known[0] !== currentId) writeStored(key, JSON.stringify(withRecentPage(known, currentId)));
  }, [currentId, key]);

  const recent = recentDestinations(pages, parseRecentPages(stored)).filter(
    (page) => page.id !== currentId,
  );
  const recentIds = new Set(recent.map((page) => page.id));
  const toItem = (page: (typeof pages)[number]) => ({
    id: page.id,
    label: page.label,
    description: page.where,
    icon: page.icon,
    keywords: page.keywords,
    onSelect: () => router.push(page.href),
  });

  const groups: CommandPaletteGroup[] = [
    ...(recent.length === 0 ? [] : [{ id: "recent", label: "Recent", items: recent.map(toItem) }]),
    {
      id: "pages",
      label: "Pages",
      items: pages.filter((page) => !recentIds.has(page.id)).map(toItem),
    },
    {
      id: "assistant",
      label: "Assistant",
      items: [
        {
          id: "ai",
          label: "AI chat",
          icon: IconComment,
          keywords: ["assistant", "ask", "chat", "help"],
          onSelect: () => router.push("/ai"),
        },
      ],
    },
    ...(planning.length === 0
      ? []
      : [
          {
            id: "planning",
            label: "Planning",
            items: planning.map((module) => ({
              id: module.id,
              label: module.label,
              description: `${module.optional ? "Optional" : "Planned"} · ${module.where}`,
              icon: module.icon,
              keywords: ["roadmap", "planned", "coming", "soon"],
              onSelect: () => setRoadmapOpen(true),
            })),
          },
        ]),
  ];

  return (
    <>
      <CommandPalette
        open={open}
        onOpenChange={onOpenChange}
        groups={groups}
        label="Search"
        placeholder="Search pages"
      />
      {planning.length === 0 ? null : (
        <RoadmapDialog open={roadmapOpen} onOpenChange={setRoadmapOpen} />
      )}
    </>
  );
}
