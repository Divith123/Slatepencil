import { AppRail, AppRailItem, Separator } from "@repo/ui";

import { useTerms } from "@/lib/institution/terms-context";

import { AI_AREA, areaLabel, RAIL_AREAS } from "../../_lib/nav/areas";
import { useNavWho } from "../../_lib/nav/visibility/use-visible-sections";
import { visibleSections } from "../../_lib/nav/visibility/visible-sections";
import type { AreaId } from "../../_lib/nav/types";
import { HelpMenu } from "../menus/help-menu";
import { NotificationsMenu } from "../menus/notifications-menu";
import { ProfileMenu, type ShellUser } from "../menus/profile-menu";

/**
 * The icon column: one icon per area, then the person, their notifications and help at the foot. The
 * foot is the same on every screen, so it is where people look for their own things.
 */
export function ShellRail({
  activeArea,
  onOpenArea,
  onPrefetchArea,
  user,
  onSearch,
}: {
  activeArea: AreaId;
  onOpenArea: (area: AreaId) => void;
  onPrefetchArea: (area: AreaId) => void;
  user: ShellUser;
  onSearch: () => void;
}) {
  const { type } = useTerms();
  const who = useNavWho();
  // An area with nothing to show this person is not on the rail (spec 4.1); Home always is.
  const areas = RAIL_AREAS.filter(
    (area) => area.id === "home" || visibleSections(area, who, "panel").length > 0,
  );

  return (
    <AppRail
      aria-label="Areas"
      footer={
        <>
          <ProfileMenu user={user} />
          <NotificationsMenu />
          <HelpMenu onSearch={onSearch} />
        </>
      }
    >
      {areas.map((area) => (
        <AppRailItem
          key={area.id}
          label={areaLabel(area, type)}
          icon={area.icon}
          active={activeArea === area.id}
          onClick={() => onOpenArea(area.id)}
          onPointerEnter={() => onPrefetchArea(area.id)}
          onFocus={() => onPrefetchArea(area.id)}
        />
      ))}
      <Separator orientation="horizontal" />
      <AppRailItem
        label={AI_AREA.label}
        icon={AI_AREA.icon}
        active={activeArea === AI_AREA.id}
        onClick={() => onOpenArea(AI_AREA.id)}
        onPointerEnter={() => onPrefetchArea(AI_AREA.id)}
        onFocus={() => onPrefetchArea(AI_AREA.id)}
      />
    </AppRail>
  );
}
