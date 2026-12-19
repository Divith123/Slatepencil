import { useMemo } from "react";

import { RecordPage } from "@/routes/_components/records/layout/record-page";
import { deleteStudents } from "../../_lib/students-api";
import { useStudentRecord } from "../../_lib/use-student-record";
import { StudentDetails } from "./student-details";
import { useStudentSections } from "./student-sections";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { SchoolClass } from "@/lib/directory/classes";
import { RELATION_LABELS } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/**
 * A student on a page: what the school keeps on them on the left, and on the right their own
 * tabs — guardians, the years they have been through — before the ones every record shares. On a
 * phone the details become a tab too.
 */
export function StudentRecordPage({
  studentId,
  classes,
  canEdit,
  canDelete,
}: {
  studentId: string;
  classes: SchoolClass[];
  canEdit: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const record = useStudentRecord(studentId);
  const { student, failed } = record;
  const ref = useMemo(() => ({ segment: "students" as const, id: studentId }), [studentId]);
  const sections = useStudentSections(record, canEdit);
  const people = (student?.guardians ?? []).map((guardian) => ({
    name: guardian.name,
    role: RELATION_LABELS[guardian.relation],
  }));

  return (
    <RecordPage
      record={ref}
      id={studentId}
      name={student ? fullName(student) : undefined}
      loaded={student !== null}
      failed={failed}
      listHref="/students"
      listLabel={`Back to ${lower(terms.person.many)}`}
      noun={lower(terms.person.one)}
      canEdit={canEdit}
      canDelete={canDelete}
      people={people}
      sections={sections}
      details={
        <StudentDetails record={record} classes={classes} canEdit={canEdit} showName={false} />
      }
      phoneDetails={<StudentDetails record={record} classes={classes} canEdit={canEdit} />}
      remove={() => deleteStudents([studentId])}
      consequences={`with their ${lower(terms.guardian.many)}, notes, tasks, files and meetings.`}
    />
  );
}
