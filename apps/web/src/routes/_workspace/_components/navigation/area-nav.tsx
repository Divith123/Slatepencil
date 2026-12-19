import { Link } from "@/lib/nav";

import {
  IconChevronDown,
  IconChevronRight,
  NavigationDrawerItem,
  NavigationDrawerSection,
} from "@repo/ui";

import { useShownPath } from "@/lib/navigation/pending";
import { useTerms } from "@/lib/institution/terms-context";

import { areaLabel, entryMatches } from "../../_lib/nav/areas";
import type { NavArea } from "../../_lib/nav/types";
import { usePlannedOpen } from "../../_lib/nav/use-planned-open";
import { useVisibleSections } from "../../_lib/nav/visibility/use-visible-sections";

/**
 * The panel beside the rail: the pages of one area, grouped, with the open page marked. Planned
 * modules follow the pages that open in each section, with a "Soon" pill and no link (spec 11.4).
 * Only those who may see the roadmap get them, and an area with many folds them behind one
 * "Show planned features" control. The Roadmap beside Help lists them all, optional ones too.
 */
export function AreaNav({ area }: { area: NavArea }) {
  const pathname = useShownPath();
  const { type } = useTerms();
  const sections = useVisibleSections(area);
  const plannedCount = sections.reduce(
    (total, section) => total + section.entries.filter((entry) => entry.href === undefined).length,
    0,
  );
  const [plannedOpen, togglePlanned] = usePlannedOpen(area.id, plannedCount);
  const shown = (
    plannedOpen
      ? sections
      : sections.map((section) => ({
          title: section.title,
          entries: section.entries.filter((entry) => entry.href !== undefined),
        }))
  ).filter((section) => section.entries.length > 0);

  return (
    <nav
      aria-label={areaLabel(area, type)}
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
    >
      {shown.map((section) => (
        <NavigationDrawerSection key={section.title} title={section.title}>
          {section.entries.map((entry) =>
            entry.href === undefined ? (
              <NavigationDrawerItem
                key={entry.id}
                render={<span />}
                icon={entry.icon}
                label={entry.label}
                modifier="soon"
              />
            ) : (
              <NavigationDrawerItem
                key={entry.id}
                render={<Link href={entry.href} />}
                icon={entry.icon}
                label={entry.label}
                active={entryMatches(entry, pathname)}
              />
            ),
          )}
        </NavigationDrawerSection>
      ))}
      {plannedCount > 0 ? (
        <NavigationDrawerSection>
          <NavigationDrawerItem
            variant="tertiary"
            icon={plannedOpen ? IconChevronDown : IconChevronRight}
            label={`${plannedOpen ? "Hide" : "Show"} planned features`}
            aria-expanded={plannedOpen}
            onClick={togglePlanned}
          />
        </NavigationDrawerSection>
      ) : null}
    </nav>
  );
}
