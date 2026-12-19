import { IconCalendarTime, IconUsers } from "@repo/ui";

import type { RecordSection } from "@/routes/_components/records/activity/record-tabs";
import { useTerms } from "@/lib/institution/terms-context";
import type { StudentRecord } from "../../_lib/use-student-record";
import { GuardiansSection } from "./guardians-section";
import { StudentHistory } from "./student-history";

/**
 * What a student's record has of its own: the adults responsible for them and the years they have
 * been through, as tabs before the ones every record shares. The count on each tab is how many
 * entries it holds.
 */
export function useStudentSections(record: StudentRecord, canEdit: boolean): RecordSection[] {
  const terms = useTerms();
  const { student } = record;
  if (!student) return [];
  return [
    {
      id: "guardians",
      label: terms.guardian.many,
      icon: IconUsers,
      count: student.guardians.length,
      content: (
        <GuardiansSection
          guardians={student.guardians}
          portal={record.portal}
          canEdit={canEdit}
          onError={record.fail}
          onAdd={record.addGuardian}
          onUpdate={record.updateGuardian}
          onRemove={record.removeGuardian}
          onInvite={record.invite}
          onRevoke={record.revoke}
        />
      ),
    },
    {
      id: "history",
      label: "History",
      icon: IconCalendarTime,
      count: student.history.length,
      content: <StudentHistory history={student.history} />,
    },
  ];
}
