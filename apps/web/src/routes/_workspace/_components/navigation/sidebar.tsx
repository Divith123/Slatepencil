import { Link } from "@/lib/nav";
import { useState } from "react";

import { IconLayers, NavigationDrawerItem, NavigationDrawerSection } from "@repo/ui";

import { useShownPath } from "@/lib/navigation/pending";
import { useTerms } from "@/lib/institution/terms-context";

import { areaLabel, entryMatches, NAV_AREAS } from "../../_lib/nav/areas";
import type { NavArea } from "../../_lib/nav/types";
import {
  useCanSeeRoadmap,
  useVisibleSections,
} from "../../_lib/nav/visibility/use-visible-sections";
import { RoadmapDialog } from "../roadmap-dialog";

/** One area as a single list, for the phone home page where there is no rail. */
function AreaList({ area }: { area: NavArea }) {
  const pathname = useShownPath();
  const { type } = useTerms();
  const entries = useVisibleSections(area, "daily").flatMap((section) => section.entries);
  if (entries.length === 0) return null;

  return (
    <NavigationDrawerSection title={areaLabel(area, type)}>
      {entries.map((entry) => (
        <NavigationDrawerItem
          key={entry.id}
          render={<Link href={entry.href ?? "/dashboard"} />}
          icon={entry.icon}
          label={entry.label}
          active={entryMatches(entry, pathname)}
        />
      ))}
    </NavigationDrawerSection>
  );
}

/**
 * The phone's navigation page: every area with the pages that can be opened today, so nothing is
 * reachable only from a desktop rail (spec 4.2). Those who may plan get one entry for the Roadmap.
 */
export function Sidebar() {
  const [roadmapOpen, setRoadmapOpen] = useState(false);
  const canSeeRoadmap = useCanSeeRoadmap();

  return (
    <nav
      aria-label="Main"
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
    >
      {NAV_AREAS.map((area) => (
        <AreaList key={area.id} area={area} />
      ))}
      {canSeeRoadmap ? (
        <NavigationDrawerSection>
          <NavigationDrawerItem
            variant="tertiary"
            icon={IconLayers}
            label="Roadmap"
            onClick={() => setRoadmapOpen(true)}
          />
          <RoadmapDialog open={roadmapOpen} onOpenChange={setRoadmapOpen} />
        </NavigationDrawerSection>
      ) : null}
    </nav>
  );
}
