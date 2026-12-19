import { Icon123, IconSchool, PropertyList } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** Where a student sits and their number, as two rows of a record's properties, in the institution's words. */
export function StudentIdentity({
  className,
  sectionName,
  admissionNumber,
}: {
  className: string | null;
  sectionName?: string | null;
  admissionNumber: string | null;
}) {
  const terms = useTerms();
  return (
    <>
      <PropertyList.Property
        icon={<IconSchool />}
        label={terms.group.one}
        placeholder={`No ${lower(terms.group.one)}`}
      >
        {className ? [className, sectionName].filter(Boolean).join(" · ") : null}
      </PropertyList.Property>
      <PropertyList.Property icon={<Icon123 />} label={terms.idNumber} placeholder="Not set">
        {admissionNumber}
      </PropertyList.Property>
    </>
  );
}
