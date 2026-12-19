import { useMemo } from "react";

import { RecordPage } from "@/routes/_components/records/layout/record-page";
import { deleteStaff } from "../../_lib/staff-api";
import { type InviteRole } from "../../_lib/types";
import { useStaffRecord } from "../../_lib/use-staff-record";
import { StaffDetails } from "./staff-details";
import { staffSections } from "./staff-sections";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/**
 * A staff member on a page: what the institution keeps on them on the left, and on the right their
 * own sign-in tab before the ones every record shares. On a phone the details become a tab too.
 */
export function StaffRecordPage({
  staffId,
  roles,
  canEdit,
  canDelete,
  canInvite,
}: {
  staffId: string;
  roles: readonly InviteRole[];
  canEdit: boolean;
  canDelete: boolean;
  canInvite: boolean;
}) {
  const record = useStaffRecord(staffId);
  const { member, failed } = record;
  const ref = useMemo(() => ({ segment: "staff" as const, id: staffId }), [staffId]);

  return (
    <RecordPage
      record={ref}
      id={staffId}
      name={member ? fullName(member) : undefined}
      loaded={member !== null}
      failed={failed}
      listHref="/staff"
      listLabel="Back to staff"
      noun="staff member"
      canEdit={canEdit}
      canDelete={canDelete}
      people={[]}
      sections={staffSections(record, roles, canEdit, canInvite)}
      details={<StaffDetails record={record} canEdit={canEdit} showName={false} />}
      phoneDetails={<StaffDetails record={record} canEdit={canEdit} />}
      remove={() => deleteStaff([staffId])}
      consequences="with their notes, tasks, files and meetings. If they can sign in, they no longer will."
    />
  );
}
