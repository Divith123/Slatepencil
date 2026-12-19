import { useState } from "react";

import { usePageTour } from "@/lib/ui/page-tour";
import { useSoundPreference } from "@repo/ui/utilities";

import { DOCS_URL, SUPPORT_EMAIL } from "@/lib/shell/support-links";
import {
  AppRailItem,
  Dropdown,
  IconBook,
  IconHelp,
  IconLayers,
  IconMail,
  IconSearch,
  Text,
} from "@repo/ui";

import { useCanSeeRoadmap } from "../../_lib/nav/visibility/use-visible-sections";
import { RoadmapDialog } from "../roadmap-dialog";

/**
 * The help icon on the rail. It always offers search, and the roadmap to those who may see it; the help centre and the
 * support address appear when the deployment has set them (see `.env.example`).
 */
export function HelpMenu({ onSearch }: { onSearch: () => void }) {
  const [roadmapOpen, setRoadmapOpen] = useState(false);
  const tour = usePageTour();
  const sounds = useSoundPreference();
  const canSeeRoadmap = useCanSeeRoadmap();

  return (
    <>
      <Dropdown.Root type="menu">
        <Dropdown.Trigger render={<AppRailItem label="Help" icon={IconHelp} />} />
        <Dropdown.Content side="right" align="end" sideOffset={8} width={260}>
          <Dropdown.Header>
            <Dropdown.Title>Help</Dropdown.Title>
          </Dropdown.Header>
          <Dropdown.Section>
            <Dropdown.ActionItem startIcon={<IconSearch size={16} />} onClick={onSearch}>
              Search Slatepencil
            </Dropdown.ActionItem>
            <Dropdown.ActionItem startIcon={<IconHelp size={16} />} onClick={tour.start}>
              Take a tour
            </Dropdown.ActionItem>
            <Dropdown.ActionItem onClick={() => sounds.setEnabled(!sounds.enabled)}>
              {sounds.enabled ? "Mute interface sounds" : "Enable interface sounds"}
            </Dropdown.ActionItem>
            {canSeeRoadmap ? (
              <Dropdown.ActionItem
                startIcon={<IconLayers size={16} />}
                onClick={() => setRoadmapOpen(true)}
              >
                Roadmap
              </Dropdown.ActionItem>
            ) : null}
            {DOCS_URL ? (
              <Dropdown.ActionItem
                startIcon={<IconBook size={16} />}
                onClick={() => window.open(DOCS_URL, "_blank", "noopener,noreferrer")}
              >
                Help centre
              </Dropdown.ActionItem>
            ) : null}
            {SUPPORT_EMAIL ? (
              <Dropdown.ActionItem
                startIcon={<IconMail size={16} />}
                onClick={() => window.location.assign(`mailto:${SUPPORT_EMAIL}`)}
              >
                Contact support
              </Dropdown.ActionItem>
            ) : null}
          </Dropdown.Section>
        </Dropdown.Content>
      </Dropdown.Root>
      {tour.error ? (
        <Text color="danger" role="alert">
          {tour.error.message}
        </Text>
      ) : null}
      <RoadmapDialog open={roadmapOpen} onOpenChange={setRoadmapOpen} />
    </>
  );
}
