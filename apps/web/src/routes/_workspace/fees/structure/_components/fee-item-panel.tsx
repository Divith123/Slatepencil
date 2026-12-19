import { useCallback, useEffect, useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconBankCard,
  IconCalendar,
  IconCash,
  IconSchool,
  SidePanel,
  Text,
  useToast,
} from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { counted, lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  DateProperty,
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFormatDate } from "@/lib/time/date-format-context";
import { chargeStudents, updateFeeItem, type FeeItemInput } from "../../_lib/fees-api";
import { formatMoney, parseMoney, toInputValue } from "@/lib/domain/money";
import type { ChargeRun, FeeItem } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";
import type { SchoolClass } from "@/lib/directory/classes";

/** One line of the fee structure: its details, editable in place, and the means to charge the students it covers. */
export function FeeItemPanel({
  item,
  currency,
  classes,
  canEdit,
  canDelete,
  onChanged,
  onCharged,
  onDelete,
  onClose,
}: {
  item: FeeItem;
  currency: string;
  classes: SchoolClass[];
  canEdit: boolean;
  canDelete: boolean;
  onChanged: (item: FeeItem) => void;
  /** Students were charged, so the totals elsewhere are out of date. */
  onCharged: () => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const { enqueueToast } = useToast();
  const people = (count: number) => counted(count, terms.person);
  const [preview, setPreview] = useState<ChargeRun | null>(null);
  const [busy, runBusy] = useBusy();

  const refreshPreview = useCallback(async () => {
    try {
      setPreview(await chargeStudents(item.id, true));
    } catch {
      setPreview(null);
    }
  }, [item.id]);

  useEffect(() => {
    setPreview(null);
    void refreshPreview();
  }, [refreshPreview, item.classId]);

  const fail = useFailureToast();

  async function change(changes: FeeItemInput) {
    onChanged(await updateFeeItem(item.id, changes));
  }

  async function charge() {
    await runBusy(async () => {
      try {
        const run = await chargeStudents(item.id, false);
        onCharged();
        await refreshPreview();
        enqueueToast({
          variant: "success",
          children: `${people(run.charged)} charged`,
          duration: 2000,
        });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const waiting = preview?.charged ?? 0;
  const where = item.className ? ` in ${item.className}` : "";

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconBankCard size="var(--t-icon-size-md)" />}>
            {item.name}
          </Chip>
        }
        menu={
          canDelete
            ? { optionsLabel: "Fee options", deleteLabel: "Remove fee", onDelete }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {item.name}
          </Heading>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Name"
            value={item.name}
            onSave={(name) => change({ name })}
          />
          <SelectProperty
            icon={<IconSchool />}
            label="Applies to"
            value={item.classId}
            options={classes.map((option) => ({ value: option.id, label: option.name }))}
            noneLabel={`Every ${lower(terms.person.one)}`}
            onSave={(classId) => change({ classId })}
          >
            {item.className ?? `Every ${lower(terms.person.one)}`}
          </SelectProperty>
          <TextProperty
            icon={<IconCash />}
            label="Amount"
            value={toInputValue(item.amount, currency)}
            display={formatMoney(item.amount, currency)}
            onSave={async (text) => {
              const amount = parseMoney(text, currency);
              if (amount === null || amount === 0) throw new Error("Enter an amount above zero.");
              await change({ amount });
            }}
          />
          <DateProperty
            icon={<IconCalendar />}
            label="Due date"
            value={item.dueDate}
            display={formatDate(item.dueDate)}
            onSave={async (dueDate) => {
              if (dueDate === null) throw new Error("A fee needs a due date.");
              await change({ dueDate });
            }}
          />
        </RecordProperties>

        <DetailSection title={`Charge ${lower(terms.person.many)}`}>
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
            }
          >
            {preview === null ? (
              <Text color="tertiary">{`Counting ${lower(terms.person.many)}…`}</Text>
            ) : preview.students === 0 ? (
              <Text color="tertiary">{`There are no ${lower(terms.person.many)}${where} yet.`}</Text>
            ) : waiting === 0 ? (
              <Text color="secondary">{`All ${people(preview.students)}${where} have been charged.`}</Text>
            ) : (
              <Text color="secondary">
                {`${waiting} of ${people(preview.students)}${where} ${waiting === 1 ? "has" : "have"} not been charged ${item.name} yet.`}
              </Text>
            )}
            {canEdit && waiting > 0 ? (
              <div>
                <Button size="sm" variant="solid" color="accent" loading={busy} onClick={charge}>
                  {`Charge ${people(waiting)}`}
                </Button>
              </div>
            ) : null}
            <Text color="tertiary">
              {`Changing this fee does not change what ${lower(terms.person.many)} were already charged.`}
            </Text>
          </div>
        </DetailSection>
      </SidePanel.Body>
    </>
  );
}
