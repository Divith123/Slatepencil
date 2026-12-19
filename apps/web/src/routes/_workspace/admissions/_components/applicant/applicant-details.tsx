import {
  Heading,
  IconAlignLeft,
  IconCalendar,
  IconFlag,
  IconHome,
  IconMail,
  IconPhone,
  IconSchool,
  IconTag,
  IconUser,
  IconUserStar,
  IconUsers,
} from "@repo/ui";

import {
  DateProperty,
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { SOURCES, SOURCE_LABELS } from "../../_lib/format";
import type { ApplicantRecord } from "../../_lib/use-applicant-record";
import { type ApplicantSource } from "../../_lib/types";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";
import {
  GENDER_LABELS,
  RELATION_LABELS,
  type Gender,
  type GuardianRelation,
} from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

const GENDER_OPTIONS = (Object.keys(GENDER_LABELS) as Gender[]).map((value) => ({
  value,
  label: GENDER_LABELS[value],
}));
const RELATION_OPTIONS = (Object.keys(RELATION_LABELS) as GuardianRelation[]).map((value) => ({
  value,
  label: RELATION_LABELS[value],
}));

/**
 * What the institution keeps on an applicant, editable in place. Where the application stands and
 * the papers live in the Application tab. Once enrolled the details live on the student.
 */
export function ApplicantDetails({
  record,
  classes,
  members,
  canEdit,
  showName = true,
}: {
  record: ApplicantRecord;
  classes: readonly SchoolClass[];
  members: readonly Member[];
  canEdit: boolean;
  /** Whether to head the details with the applicant's name; a page that already shows it leaves it out. */
  showName?: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const { applicant, fail, change } = record;
  if (!applicant) return null;
  const editable = canEdit && applicant.stage !== "enrolled";
  // An offer is for a section of the group applied for, so the group is fixed while one stands.
  const groupLocked = applicant.offerSectionId !== null;

  return (
    <>
      {showName ? (
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {fullName(applicant)}
          </Heading>
        </div>
      ) : null}

      <RecordProperties disabled={!editable} onError={fail}>
        <TextProperty
          icon={<IconAlignLeft />}
          label="First name"
          value={applicant.firstName}
          onSave={(firstName) => change({ firstName })}
        />
        <TextProperty
          icon={<IconAlignLeft />}
          label="Last name"
          placeholder="Set last name"
          value={applicant.lastName}
          onSave={(lastName) => change({ lastName })}
        />
        <SelectProperty
          icon={<IconSchool />}
          label="Applying for"
          placeholder={`Set ${lower(terms.group.one)}`}
          value={applicant.classId}
          options={classes.map((item) => ({ value: item.id, label: item.name }))}
          noneLabel="Not chosen yet"
          disabled={groupLocked}
          onSave={(classId) => change({ classId })}
        />
        <TextProperty
          icon={<IconUser />}
          label={`${terms.guardian.one} name`}
          placeholder="Set name"
          value={applicant.guardianName}
          onSave={(guardianName) => change({ guardianName })}
        />
        <SelectProperty
          icon={<IconUsers />}
          label="Relation"
          value={applicant.guardianRelation}
          options={RELATION_OPTIONS}
          onSave={async (guardianRelation) => {
            if (guardianRelation !== null) await change({ guardianRelation });
          }}
        />
        <TextProperty
          icon={<IconPhone />}
          label="Phone"
          placeholder="Set phone"
          value={applicant.phone}
          onSave={(phone) => change({ phone })}
        />
        <TextProperty
          icon={<IconMail />}
          label="Email"
          placeholder="Set email"
          value={applicant.email}
          onSave={(email) => change({ email })}
        />
        <SelectProperty
          icon={<IconTag />}
          label="Source"
          value={applicant.source}
          options={SOURCES.map((value: ApplicantSource) => ({
            value,
            label: SOURCE_LABELS[value],
          }))}
          onSave={async (source) => {
            if (source !== null) await change({ source });
          }}
        />
        {applicant.stage === "enquiry" ? (
          <>
            <SelectProperty
              icon={<IconUserStar />}
              label="Owner"
              value={applicant.ownerId}
              options={members.map((member) => ({ value: member.id, label: member.name }))}
              noneLabel="Nobody"
              onSave={(ownerId) => change({ ownerId })}
            >
              {applicant.ownerName === "" ? "Nobody" : applicant.ownerName}
            </SelectProperty>
            <TextProperty
              icon={<IconFlag />}
              label="Campaign"
              placeholder="Set campaign"
              value={applicant.campaign}
              onSave={(campaign) => change({ campaign })}
            />
          </>
        ) : null}
        <SelectProperty
          icon={<IconUser />}
          label="Gender"
          placeholder="Set gender"
          value={applicant.gender}
          options={GENDER_OPTIONS}
          noneLabel="Not set"
          onSave={(gender) => change({ gender })}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Date of birth"
          placeholder="Set date of birth"
          value={applicant.dateOfBirth}
          display={applicant.dateOfBirth ? formatDate(applicant.dateOfBirth) : null}
          onSave={(dateOfBirth) => change({ dateOfBirth })}
        />
        <TextProperty
          icon={<IconHome />}
          label="Address"
          placeholder="Set address"
          value={applicant.address}
          onSave={(address) => change({ address })}
        />
      </RecordProperties>
    </>
  );
}
