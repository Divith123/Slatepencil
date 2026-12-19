import {
  Heading,
  Icon123,
  IconAlignLeft,
  IconCalendar,
  IconHome,
  IconLayers,
  IconSchool,
  IconUser,
  Tag,
} from "@repo/ui";

import {
  DateProperty,
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFormatDate } from "@/lib/time/date-format-context";
import type { StudentRecord } from "../../_lib/use-student-record";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { SchoolClass } from "@/lib/directory/classes";
import { GENDER_LABELS, type Gender } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

const GENDER_OPTIONS = (Object.keys(GENDER_LABELS) as Gender[]).map((value) => ({
  value,
  label: GENDER_LABELS[value],
}));

/** What the school keeps on a student, editable in place. The record's own sections live in tabs. */
export function StudentDetails({
  record,
  classes,
  canEdit,
  showName = true,
}: {
  record: StudentRecord;
  classes: SchoolClass[];
  canEdit: boolean;
  /** Whether to head the details with the student's name; a page that already shows it leaves it out. */
  showName?: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const { student, fail, change } = record;
  if (!student) return null;

  const classOptions = classes.map((item) => ({ value: item.id, label: item.name }));
  const sectionOptions = (classes.find((item) => item.id === student.classId)?.sections ?? []).map(
    (section) => ({ value: section.id, label: section.name }),
  );

  return (
    <>
      {showName ? (
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {fullName(student)}
          </Heading>
        </div>
      ) : null}
      {student.status === "former" ? (
        <div className={"slatepencil-px_3 slatepencil-pt_2"}>
          <Tag color="gray" weight="medium">
            Former {lower(terms.person.one)}
          </Tag>
        </div>
      ) : null}
      <RecordProperties disabled={!canEdit} onError={fail}>
        <TextProperty
          icon={<IconAlignLeft />}
          label="First name"
          value={student.firstName}
          onSave={(firstName) => change({ firstName })}
        />
        <TextProperty
          icon={<IconAlignLeft />}
          label="Last name"
          placeholder="Set last name"
          value={student.lastName}
          onSave={(lastName) => change({ lastName })}
        />
        <TextProperty
          icon={<Icon123 />}
          label={terms.idNumber}
          placeholder={`Set ${lower(terms.idNumber)}`}
          value={student.admissionNumber ?? ""}
          onSave={(admissionNumber) => change({ admissionNumber })}
        />
        <SelectProperty
          icon={<IconUser />}
          label="Gender"
          placeholder="Set gender"
          value={student.gender}
          options={GENDER_OPTIONS}
          noneLabel="Not set"
          onSave={(gender) => change({ gender })}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Date of birth"
          placeholder="Set date of birth"
          value={student.dateOfBirth}
          display={student.dateOfBirth ? formatDate(student.dateOfBirth) : null}
          onSave={(dateOfBirth) => change({ dateOfBirth })}
        />
        <SelectProperty
          icon={<IconSchool />}
          label={terms.group.one}
          placeholder={`Set ${lower(terms.group.one)}`}
          value={student.classId}
          options={classOptions}
          noneLabel={`No ${lower(terms.group.one)}`}
          onSave={(classId) => change({ classId })}
        />
        <SelectProperty
          icon={<IconLayers />}
          label={terms.section.one}
          placeholder={
            student.classId
              ? `Set ${lower(terms.section.one)}`
              : `Choose a ${lower(terms.group.one)} first`
          }
          value={student.sectionId}
          options={sectionOptions}
          noneLabel={`No ${lower(terms.section.one)}`}
          disabled={!student.classId}
          onSave={(sectionId) => change({ sectionId })}
        />
        <DateProperty
          icon={<IconCalendar />}
          label={terms.joined}
          placeholder={`Set ${lower(terms.joined.replace(/ on$/, " date"))}`}
          value={student.admissionDate}
          display={student.admissionDate ? formatDate(student.admissionDate) : null}
          onSave={(admissionDate) => change({ admissionDate })}
        />
        <TextProperty
          icon={<IconHome />}
          label="Address"
          placeholder="Set address"
          value={student.address}
          onSave={(address) => change({ address })}
        />
      </RecordProperties>
    </>
  );
}
