import { createContext, useMemo, type ReactNode } from "react";
import { useRouter } from "@/lib/nav";

import { Avatar, Chip, SidePanel } from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordTabs } from "@/routes/_components/records/activity/record-tabs";
import { type Applicant } from "../../_lib/types";
import { useApplicantRecord, type ApplicantRecord } from "../../_lib/use-applicant-record";
import { ApplicantActions } from "./applicant-actions";
import { ApplicantDetails } from "./applicant-details";
import { applicantSections } from "./applicant-sections";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/** The record open in this panel, for footer content a view adds of its own. */
export const ApplicantFooterContext = createContext<{
  record: ApplicantRecord;
  applicant: Applicant;
} | null>(null);

/**
 * The open applicant beside the list: what can be done next in the footer, their details as the
 * first tab, then where the application stands with the papers, and the tabs every record has.
 */
export function ApplicantPanel({
  applicantId,
  classes,
  members,
  canEdit,
  canDelete,
  canEnroll,
  footerExtras,
  onChanged,
  onDelete,
  onClose,
}: {
  applicantId: string;
  classes: readonly SchoolClass[];
  members: readonly Member[];
  canEdit: boolean;
  canDelete: boolean;
  canEnroll: boolean;
  /** Extra footer content a caller adds for its own view of the record, such as the leads inbox. */
  footerExtras?: ReactNode;
  onChanged: (applicant: Applicant) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const router = useRouter();
  const record = useApplicantRecord(applicantId, onChanged);
  const { applicant, failed } = record;
  const ref = useMemo(() => ({ segment: "applicants" as const, id: applicantId }), [applicantId]);
  const footerScope = useMemo(
    () => (applicant ? { record, applicant } : null),
    [record, applicant],
  );
  const name = applicant ? fullName(applicant) : "";
  const open = (studentId: string) => router.push(`/students/${studentId}`);

  return (
    <>
      <RecordPanelTopBar
        chip={
          applicant ? (
            <Chip
              variant="soft"
              startElement={
                <Avatar colorSeed={applicant.id} name={name} shape="circle" size="xs" />
              }
            >
              {name}
            </Chip>
          ) : null
        }
        open={{ href: `/admissions/${applicantId}`, label: "Open as a page" }}
        menu={
          canDelete && applicant
            ? { optionsLabel: "Applicant options", deleteLabel: "Delete applicant", onDelete }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!applicant ? (
          <PanelPlaceholder error={failed} />
        ) : (
          <RecordTabs
            record={ref}
            canEdit={canEdit}
            people={[]}
            sections={applicantSections({ record, applicant, canEdit, onEnrolled: open })}
            details={
              <ApplicantDetails
                record={record}
                classes={classes}
                members={members}
                canEdit={canEdit}
              />
            }
          />
        )}
      </SidePanel.Body>
      {canEdit && applicant ? (
        <SidePanel.Footer>
          {footerExtras ? (
            <ApplicantFooterContext.Provider value={footerScope}>
              {footerExtras}
            </ApplicantFooterContext.Provider>
          ) : null}
          <ApplicantActions
            record={record}
            applicant={applicant}
            canEnroll={canEnroll}
            onEnrolled={open}
          />
        </SidePanel.Footer>
      ) : null}
    </>
  );
}
