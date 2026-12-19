import {
  Heading,
  Icon123,
  IconAlignLeft,
  IconBriefcase,
  IconCalendar,
  IconHome,
  IconLayers,
  IconMail,
  IconMortarboard,
  IconPhone,
  IconShield,
  IconUser,
} from "@repo/ui";

import {
  DateProperty,
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { CATEGORIES, STATUSES, STATUS_LABELS, categoryLabel } from "../../_lib/format";
import type { StaffRecord } from "../../_lib/use-staff-record";
import { GENDER_LABELS, type Gender } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

const GENDER_OPTIONS = (Object.keys(GENDER_LABELS) as Gender[]).map((value) => ({
  value,
  label: GENDER_LABELS[value],
}));

/** What the institution keeps on a staff member, editable in place. Access lives in its own tab. */
export function StaffDetails({
  record,
  canEdit,
  showName = true,
}: {
  record: StaffRecord;
  canEdit: boolean;
  /** Whether to head the details with the person's name; a page that already shows it leaves it out. */
  showName?: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const { member, fail, change } = record;
  if (!member) return null;

  return (
    <>
      {showName ? (
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {fullName(member)}
          </Heading>
        </div>
      ) : null}
      <RecordProperties disabled={!canEdit} onError={fail}>
        <TextProperty
          icon={<IconAlignLeft />}
          label="First name"
          value={member.firstName}
          onSave={(firstName) => change({ firstName })}
        />
        <TextProperty
          icon={<IconAlignLeft />}
          label="Last name"
          placeholder="Set last name"
          value={member.lastName}
          onSave={(lastName) => change({ lastName })}
        />
        <SelectProperty
          icon={<IconMortarboard />}
          label="Type of work"
          value={member.category}
          options={CATEGORIES.map((value) => ({ value, label: categoryLabel(value, terms) }))}
          onSave={async (category) => {
            if (category !== null) await change({ category });
          }}
        />
        <TextProperty
          icon={<IconBriefcase />}
          label="Designation"
          placeholder="Set designation"
          value={member.designation}
          onSave={(designation) => change({ designation })}
        />
        <TextProperty
          icon={<IconLayers />}
          label="Department"
          placeholder="Set department"
          value={member.department}
          onSave={(department) => change({ department })}
        />
        <SelectProperty
          icon={<IconShield />}
          label="Status"
          value={member.status}
          options={STATUSES.map((value) => ({ value, label: STATUS_LABELS[value] }))}
          onSave={async (status) => {
            if (status !== null) await change({ status });
          }}
        />
        <TextProperty
          icon={<Icon123 />}
          label="Employee ID"
          placeholder="Set employee ID"
          value={member.employeeId ?? ""}
          onSave={(employeeId) => change({ employeeId })}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Joined on"
          placeholder="Set joining date"
          value={member.joinedOn}
          display={member.joinedOn ? formatDate(member.joinedOn) : null}
          onSave={(joinedOn) => change({ joinedOn })}
        />
        <TextProperty
          icon={<IconPhone />}
          label="Phone"
          placeholder="Set phone"
          value={member.phone}
          onSave={(phone) => change({ phone })}
        />
        <TextProperty
          icon={<IconMail />}
          label="Email"
          placeholder="Set email"
          value={member.email}
          onSave={(email) => change({ email })}
        />
        <SelectProperty
          icon={<IconUser />}
          label="Gender"
          placeholder="Set gender"
          value={member.gender}
          options={GENDER_OPTIONS}
          noneLabel="Not set"
          onSave={(gender) => change({ gender })}
        />
        <DateProperty
          icon={<IconCalendar />}
          label="Date of birth"
          placeholder="Set date of birth"
          value={member.dateOfBirth}
          display={member.dateOfBirth ? formatDate(member.dateOfBirth) : null}
          onSave={(dateOfBirth) => change({ dateOfBirth })}
        />
        <TextProperty
          icon={<IconBriefcase />}
          label="Qualification"
          placeholder="Set qualification"
          value={member.qualification}
          onSave={(qualification) => change({ qualification })}
        />
        <TextProperty
          icon={<IconHome />}
          label="Address"
          placeholder="Set address"
          value={member.address}
          onSave={(address) => change({ address })}
        />
      </RecordProperties>
    </>
  );
}
