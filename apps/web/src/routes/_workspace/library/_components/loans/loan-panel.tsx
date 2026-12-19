import {
  Avatar,
  Button,
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconBook,
  IconCalendar,
  IconCalendarTime,
  IconCash,
  IconTag,
  IconUser,
  PropertyList,
  SidePanel,
} from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { formatMoney } from "@/lib/domain/money";
import { LOAN_STATUS_LABELS, type Loan } from "../../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";

/**
 * One copy with a person, opened from the loans list: who has it, what it is, when it is due and
 * what it cost. A loan is not edited; it is renewed or taken back.
 */
export function LoanPanel({
  loan,
  canWrite,
  currency,
  maxRenewals,
  busy,
  onRenew,
  onReturn,
  onClose,
}: {
  loan: Loan;
  canWrite: boolean;
  currency: string;
  /** How many times this library lets a loan be renewed. */
  maxRenewals: number;
  busy: boolean;
  onRenew: (loan: Loan) => void;
  onReturn: (loan: Loan) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const record = loan.staffId ? `/staff/${loan.staffId}` : `/students/${loan.studentId}`;
  const canRenew = loan.status === "issued" && loan.renewals < maxRenewals;

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip
            variant="soft"
            startElement={
              <Avatar
                colorSeed={loan.studentId ?? loan.staffId ?? loan.id}
                name={loan.studentName}
                shape="circle"
                size="xs"
              />
            }
          >
            {loan.studentName}
          </Chip>
        }
        open={{ href: record, label: "Open their record" }}
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {loan.bookTitle}
          </Heading>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconUser />} label="Borrower">
            {loan.studentName}
          </PropertyList.Property>
          <PropertyList.Property
            icon={<IconAlignLeft />}
            label={loan.staffId ? "Employee ID" : terms.idNumber}
            placeholder="None"
          >
            {loan.admissionNumber || null}
          </PropertyList.Property>
          <PropertyList.Property
            icon={<IconTag />}
            label={loan.staffId ? "Role" : terms.group.one}
            placeholder="None"
          >
            {loan.className || null}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconBook />} label="Book">
            {loan.bookTitle}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Issued">
            {formatDate(loan.issuedOn)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendarTime />} label="Due back">
            {formatDate(loan.dueOn)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Returned" placeholder="Not yet">
            {formatDate(loan.returnedOn) || null}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Status">
            {LOAN_STATUS_LABELS[loan.status]}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Renewed">
            {`${loan.renewals} of ${maxRenewals}`}
          </PropertyList.Property>
          {loan.fineAmount > 0 ? (
            <PropertyList.Property icon={<IconCash />} label="Fine">
              {formatMoney(loan.fineAmount, currency)}
            </PropertyList.Property>
          ) : null}
        </PropertyList.Root>

        {canWrite && loan.returnedOn === null ? (
          <DetailSection title="Actions">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2 slatepencil-px_3"
              }
            >
              {canRenew ? (
                <Button size="sm" variant="outline" loading={busy} onClick={() => onRenew(loan)}>
                  Renew
                </Button>
              ) : null}
              <Button size="sm" variant="solid" color="accent" onClick={() => onReturn(loan)}>
                Take back
              </Button>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>
    </>
  );
}
