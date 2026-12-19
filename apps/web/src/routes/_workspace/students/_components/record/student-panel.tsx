import { useMemo } from "react";

import { Avatar, Chip, SidePanel } from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordTabs } from "@/routes/_components/records/activity/record-tabs";
import { useStudentRecord } from "../../_lib/use-student-record";
import { StudentDetails } from "./student-details";
import { useStudentSections } from "./student-sections";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { SchoolClass } from "@/lib/directory/classes";
import { RELATION_LABELS, type StudentSummary } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/**
 * The open student beside the list: their details as the first tab, then their own — guardians,
 * the years they have been through — before the tabs every record has.
 */
export function StudentPanel({
  studentId,
  classes,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  studentId: string;
  classes: SchoolClass[];
  canEdit: boolean;
  canDelete: boolean;
  onChanged: (student: StudentSummary) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const record = useStudentRecord(studentId, onChanged);
  const { student, failed } = record;
  const ref = useMemo(() => ({ segment: "students" as const, id: studentId }), [studentId]);
  const sections = useStudentSections(record, canEdit);
  const name = student ? fullName(student) : "";
  const people = (student?.guardians ?? []).map((guardian) => ({
    name: guardian.name,
    role: RELATION_LABELS[guardian.relation],
  }));

  return (
    <>
      <RecordPanelTopBar
        chip={
          student ? (
            <Chip
              variant="soft"
              startElement={<Avatar colorSeed={student.id} name={name} shape="circle" size="xs" />}
            >
              {name}
            </Chip>
          ) : null
        }
        open={{ href: `/students/${studentId}`, label: "Open as a page" }}
        menu={
          canDelete && student
            ? {
                optionsLabel: `${terms.person.one} options`,
                deleteLabel: `Delete ${lower(terms.person.one)}`,
                onDelete,
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!student ? (
          <PanelPlaceholder error={failed} />
        ) : (
          <RecordTabs
            record={ref}
            canEdit={canEdit}
            people={people}
            sections={sections}
            details={<StudentDetails record={record} classes={classes} canEdit={canEdit} />}
          />
        )}
      </SidePanel.Body>
    </>
  );
}
