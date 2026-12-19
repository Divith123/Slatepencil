import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { RecordPage } from "@/routes/_components/records/layout/record-page";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { deleteApplicants } from "../../_lib/admissions-api";
import { useApplicantRecord } from "../../_lib/use-applicant-record";
import { ApplicantActions } from "./applicant-actions";
import { ApplicantDetails } from "./applicant-details";
import { applicantSections } from "./applicant-sections";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/**
 * An applicant on a page: what the institution keeps on them on the left, and on the right the
 * Application tab — where the application stands and the papers to check — before the tabs every
 * record shares. What can be done next leads the header. On a phone the details become a tab too.
 */
export function ApplicantRecordPage({
  applicantId,
  classes,
  members,
  canEdit,
  canDelete,
  canEnroll,
}: {
  applicantId: string;
  classes: readonly SchoolClass[];
  members: readonly Member[];
  canEdit: boolean;
  canDelete: boolean;
  canEnroll: boolean;
}) {
  const terms = useTerms();
  const router = useRouter();
  const record = useApplicantRecord(applicantId);
  const { applicant, failed } = record;
  const ref = useMemo(() => ({ segment: "applicants" as const, id: applicantId }), [applicantId]);
  const open = (studentId: string) => router.push(`/students/${studentId}`);

  return (
    <RecordPage
      record={ref}
      id={applicantId}
      name={applicant ? fullName(applicant) : undefined}
      loaded={applicant !== null}
      failed={failed}
      listHref="/admissions"
      listLabel={`Back to ${lower(terms.admissions)}`}
      noun="applicant"
      canEdit={canEdit}
      canDelete={canDelete}
      people={[]}
      sections={
        applicant ? applicantSections({ record, applicant, canEdit, onEnrolled: open }) : undefined
      }
      actions={
        canEdit && applicant ? (
          <ApplicantActions
            record={record}
            applicant={applicant}
            canEnroll={canEnroll}
            onEnrolled={open}
          />
        ) : undefined
      }
      details={
        <ApplicantDetails
          record={record}
          classes={classes}
          members={members}
          canEdit={canEdit}
          showName={false}
        />
      }
      phoneDetails={
        <ApplicantDetails record={record} classes={classes} members={members} canEdit={canEdit} />
      }
      remove={() => deleteApplicants([applicantId])}
      consequences={`with their notes, tasks, files and meetings. ${applicant?.studentId ? `The ${lower(terms.person.one)} they became is not deleted.` : ""}`.trim()}
    />
  );
}
