import { canDo, type Access } from "@/lib/auth/permissions";
import type { SecurityEventEntry } from "@/lib/domain/security";
import { IconClock, IconLock, IconUserPlus, IconUsers } from "@repo/ui";

import { TabbedPage, type PageTab } from "../../_components/tabbed-page";
import { ActivityTab } from "./activity-tab";
import type { Invitation } from "../_lib/types";
import { InviteTab } from "./invite-tab";
import { RolesTab } from "./roles-tab";
import { TeamTab } from "./team-tab";
import type { Member, Role } from "@/lib/directory/members";

export function MembersView({
  access,
  members,
  invitations,
  roles,
  events,
  initialTab,
}: {
  access: Access;
  members: Member[];
  invitations: Invitation[];
  roles: Role[];
  events: SecurityEventEntry[];
  initialTab?: string;
}) {
  const canManage = canDo(access.permissions, "settings.members");
  const canSeeRoles = canManage || canDo(access.permissions, "settings.roles");
  const canSeeLog = canDo(access.permissions, "settings.security");

  const tabs: PageTab[] = [
    { id: "team", label: "Team", icon: IconUsers },
    ...(canManage ? [{ id: "invite", label: "Invite", icon: IconUserPlus }] : []),
    ...(canSeeRoles ? [{ id: "roles", label: "Roles", icon: IconLock }] : []),
    ...(canSeeLog ? [{ id: "activity", label: "Activity", icon: IconClock }] : []),
  ];

  return (
    <TabbedPage label="Workspace members" tabs={tabs} initialTab={initialTab}>
      {(tab) =>
        tab === "invite" ? (
          <InviteTab invitations={invitations} roles={roles} />
        ) : tab === "roles" ? (
          <RolesTab roles={roles} />
        ) : tab === "activity" ? (
          <ActivityTab events={events} />
        ) : (
          <TeamTab members={members} canOpen={canManage} />
        )
      }
    </TabbedPage>
  );
}
