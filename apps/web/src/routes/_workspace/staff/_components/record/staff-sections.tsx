import { IconLock } from "@repo/ui";

import type { RecordSection } from "@/routes/_components/records/activity/record-tabs";
import type { InviteRole } from "../../_lib/types";
import type { StaffRecord } from "../../_lib/use-staff-record";
import { SignInSection } from "./sign-in-section";

/**
 * What a staff member's record has of its own: whether they can sign in, and the way to give them
 * that access, as a tab before the ones every record shares.
 */
export function staffSections(
  record: StaffRecord,
  roles: readonly InviteRole[],
  canEdit: boolean,
  canInvite: boolean,
): RecordSection[] {
  const { member } = record;
  if (!member) return [];
  return [
    {
      id: "signin",
      label: "Sign-in",
      icon: IconLock,
      content: (
        <SignInSection
          key={`${member.id}:${member.access.state}`}
          member={member}
          roles={roles}
          canInvite={canInvite && canEdit}
          onInvite={record.invite}
          onCancel={record.cancelInvitation}
          onError={record.fail}
        />
      ),
    },
  ];
}
