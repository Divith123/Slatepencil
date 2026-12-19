import type { Terms } from "@/lib/institution/terms";

import { entryMatches } from "../areas";
import { availability, capabilitiesFor } from "./availability";
import { stateOf, type FeatureState, type NavArea, type NavEntry } from "../types";

interface ResolvedEntry extends Pick<NavEntry, "id" | "icon" | "href" | "alsoMatches"> {
  label: string;
  state: FeatureState;
  /** An institution of this type can switch it on, but has not: the Roadmap says so. */
  optional: boolean;
}

export interface ResolvedSection {
  title: string;
  entries: ResolvedEntry[];
}

/**
 * `daily` is only the pages that open, for a role that may open them (phone list, search, tests).
 * `panel` is the sidebar: those pages, then, for the people who plan, the modules still to come with
 * a "Soon" pill, each section in that order. `roadmap` is the full list of what is not built (spec
 * 12.2), optional modules included. Nothing planned ever links anywhere.
 */
export type NavMode = "daily" | "panel" | "roadmap";

export interface NavWho {
  terms: Terms;
  /** The kind of institution (`coaching`, `open-university`), which can add or drop modules its type decides. */
  kind: string;
  /** Capabilities the institution has switched on, beyond those its kind implies. */
  capabilities?: readonly string[];
  can: (permission: string) => boolean;
  owner: boolean;
  /** Whether the panel also shows planned modules: for the people who may see the roadmap only. */
  planned?: boolean;
}

/**
 * The sections of an area as one person sees them (spec 12.1), checking each condition on its own:
 * the module applies to this type and kind, the institution has its capability, and, for a page
 * that opens, the role may open it. Labels come in the institution's own words. A section or an
 * area left with nothing disappears. A page is never inferred from the label.
 * This is the menu, not the lock: the server checks every request again (spec 12.1, law 3).
 * FUTURE(spec 12.1): `surface`, `scope` (self, assigned, site) and `siteIds` are not modelled; the
 * web app has one staff surface and one institution at a time. `pilot` and `maintenance` states, and
 * a per-institution feature flag, wait for the flags to exist.
 */
export function visibleSections(area: NavArea, who: NavWho, mode: NavMode): ResolvedSection[] {
  const { terms, can, owner } = who;
  const where = {
    type: terms.type,
    kind: who.kind,
    capabilities: capabilitiesFor(who.kind, who.capabilities),
  };
  return area.sections
    .map((section) => {
      const entries: ResolvedEntry[] = [];
      for (const entry of section.entries) {
        const fit = availability(entry, where);
        const state = stateOf(entry);
        if (mode !== "roadmap" && entry.href === undefined) {
          // A planned module sits in the panel only for those who plan, and only where the type has it.
          if (mode !== "panel" || !who.planned || fit !== "yes" || state !== "planned") continue;
        } else if (mode !== "roadmap") {
          if (fit !== "yes") continue;
          if (state !== "ready" && state !== "partial") continue;
          if (entry.owner && !owner) continue;
          if (entry.permission !== undefined && !can(entry.permission)) continue;
        } else {
          // The Roadmap lists what is not built for a type that has it, and what is optional for a
          // type that can switch it on, built or not. What already opens is in the daily panel.
          const listed = fit === "optional" || (fit === "yes" && state === "planned");
          if (!listed) continue;
        }
        entries.push({
          id: entry.id,
          label: typeof entry.label === "function" ? entry.label(terms) : entry.label,
          icon: entry.icon,
          href: entry.href,
          alsoMatches: entry.alsoMatches,
          state,
          optional: fit === "optional",
        });
      }
      // The pages that open come first, then the ones that are coming, each in the order of the work.
      const opens = entries.filter((entry) => entry.href !== undefined);
      const coming = entries.filter((entry) => entry.href === undefined);
      return { title: section.title, entries: opens.concat(coming) };
    })
    .filter((section) => section.entries.length > 0);
}

/**
 * Where choosing an area on the rail leads (spec 4.2): the last page the person had open there, if
 * they may still open it, otherwise the first page of the area that opens. Nothing when the area has
 * no page for this person, so a planned-only area never takes the person off the page they are on.
 */
export function landingHref(area: NavArea, who: NavWho, last?: string): string | undefined {
  const sections = visibleSections(area, who, "daily");
  const stillOpens =
    last !== undefined &&
    sections.some((section) => section.entries.some((entry) => entryMatches(entry, last)));
  return stillOpens ? last : sections[0]?.entries[0]?.href;
}
