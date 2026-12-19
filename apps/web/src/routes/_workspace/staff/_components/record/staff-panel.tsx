import { useMemo } from "react";

import { Avatar, Chip, SidePanel } from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordTabs } from "@/routes/_components/records/activity/record-tabs";
import { type InviteRole, type StaffMember } from "../../_lib/types";
import { useStaffRecord } from "../../_lib/use-staff-record";
import { StaffDetails } from "./staff-details";
import { staffSections } from "./staff-sections";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/**
 * The open staff member beside the list: their details as the first tab, then their sign-in, and
 * the tabs every record has.
 */
export function StaffPanel({
  staffId,
  roles,
  canEdit,
  canDelete,
  canInvite,
  onChanged,
  onDelete,
  onClose,
}: {
  staffId: string;
  roles: readonly InviteRole[];
  canEdit: boolean;
  canDelete: boolean;
  canInvite: boolean;
  onChanged: (member: StaffMember) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const record = useStaffRecord(staffId, onChanged);
  const { member, failed } = record;
  const ref = useMemo(() => ({ segment: "staff" as const, id: staffId }), [staffId]);
  const name = member ? fullName(member) : "";

  return (
    <>
      <RecordPanelTopBar
        chip={
          member ? (
            <Chip
              variant="soft"
              startElement={<Avatar colorSeed={member.id} name={name} shape="circle" size="xs" />}
            >
              {name}
            </Chip>
          ) : null
        }
        open={{ href: `/staff/${staffId}`, label: "Open as a page" }}
        menu={
          canDelete && member
            ? {
                optionsLabel: "Staff options",
                deleteLabel: "Delete staff member",
                onDelete,
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!member ? (
          <PanelPlaceholder error={failed} />
        ) : (
          <RecordTabs
            record={ref}
            canEdit={canEdit}
            people={[]}
            sections={staffSections(record, roles, canEdit, canInvite)}
            details={<StaffDetails record={record} canEdit={canEdit} />}
          />
        )}
      </SidePanel.Body>
    </>
  );
}
