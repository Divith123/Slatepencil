import { useCallback, useEffect, useState } from "react";

import {
  Avatar,
  Button,
  Chip,
  DetailSection,
  Heading,
  IconCash,
  IconCheck,
  IconPhone,
  IconPlus,
  IconPrinter,
  IconSquareRoundedCheck,
  IconUsers,
  LightIconButton,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { useTerms } from "@/lib/institution/terms-context";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { StudentIdentity } from "@/routes/_components/records/student-identity";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { createCharges, fetchLedger, removeCharge, updateCharge } from "../../_lib/fees-api";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";
import { type Ledger, type Receipt } from "../../_lib/types";
import { ChargeForm } from "./charge-form";
import { ChargeRow, PaymentRow } from "./ledger-rows";
import { PaymentForm } from "./payment-form";

type Mode = { kind: "ledger" } | { kind: "pay" } | { kind: "paid"; receipt: Receipt };

/** One student's fees: what they owe, what they paid, and the means to take a payment. */
export function StudentFeesPanel({
  studentId,
  canEdit,
  canDelete,
  onChanged,
  onClose,
}: {
  studentId: string;
  canEdit: boolean;
  canDelete: boolean;
  /** Something changed, so the list and its totals should be read again. */
  onChanged: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [ledger, setLedger] = useState<Ledger | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [mode, setMode] = useState<Mode>({ kind: "ledger" });
  const [adding, setAdding] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setLedger(await fetchLedger(studentId));
      setFailed(null);
    } catch (failure) {
      setFailed(failure instanceof Error ? failure.message : "The fees could not be loaded.");
    }
  }, [studentId]);

  useEffect(() => {
    void load();
  }, [load]);

  const fail = useFailureToast();

  /** Runs a change, then shows what the server now says and tells the list. */
  async function change(action: () => Promise<unknown>) {
    await action();
    await load();
    onChanged();
  }

  const name = ledger ? fullName(ledger.student) : "";
  const currency = ledger?.currency ?? "USD";
  const charges = ledger?.charges ?? [];
  const billed = charges.reduce((sum, charge) => sum + charge.amount - charge.discount, 0);
  const paid = charges.reduce((sum, charge) => sum + charge.paid, 0);
  const owing = charges.filter((charge) => charge.balance > 0);
  const balance = billed - paid;

  if (mode.kind === "pay" && ledger) {
    return (
      <PaymentForm
        studentId={studentId}
        charges={owing}
        currency={currency}
        today={ledger.today}
        onClose={() => setMode({ kind: "ledger" })}
        onRecorded={(receipt) => {
          setMode({ kind: "paid", receipt });
          void load();
          onChanged();
        }}
      />
    );
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          ledger ? (
            <Chip
              variant="soft"
              startElement={
                <Avatar colorSeed={ledger.student.id} name={name} shape="circle" size="xs" />
              }
            >
              {name}
            </Chip>
          ) : null
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        {!ledger ? (
          <PanelPlaceholder error={failed} />
        ) : mode.kind === "paid" ? (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_3 slatepencil-px_6 slatepencil-py_10 slatepencil-ta_center"
            }
          >
            <IconSquareRoundedCheck size="var(--t-icon-size-lg)" aria-hidden />
            <Heading level={2} size="md">
              Payment recorded
            </Heading>
            <Text color="secondary">
              {formatMoney(mode.receipt.amount, currency)} received from {name}. Receipt{" "}
              {receiptLabel(mode.receipt.receiptNumber)}.
            </Text>
            <div className={"slatepencil-d_flex slatepencil-gap_2 slatepencil-pt_1"}>
              <Button
                href={`/receipts/${mode.receipt.id}?print=1`}
                target="_blank"
                variant="solid"
                color="accent"
                startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
              >
                Print receipt
              </Button>
              <Button
                startIcon={<IconCheck size="var(--t-icon-size-md)" />}
                onClick={() => setMode({ kind: "ledger" })}
              >
                Done
              </Button>
            </div>
          </div>
        ) : (
          <>
            <div className={"slatepencil-px_3 slatepencil-pt_3"}>
              <Heading level={2} size="lg">
                {name}
              </Heading>
            </div>
            <PropertyList.Root>
              <StudentIdentity
                className={ledger.student.className}
                sectionName={ledger.student.sectionName}
                admissionNumber={ledger.student.admissionNumber}
              />
              <PropertyList.Property
                icon={<IconUsers />}
                label={terms.guardian.one}
                placeholder="None added"
              >
                {ledger.student.guardianName}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconPhone />} label="Phone" placeholder="Not set">
                {ledger.student.guardianPhone}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconCash />} label="Billed">
                {formatMoney(billed, currency)}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconSquareRoundedCheck />} label="Paid">
                {formatMoney(paid, currency)}
              </PropertyList.Property>
              <PropertyList.Property icon={<IconCash />} label="Balance">
                {formatMoney(balance, currency)}
              </PropertyList.Property>
            </PropertyList.Root>

            <DetailSection
              title="Fees"
              count={charges.length}
              action={
                canEdit && !adding ? (
                  <LightIconButton
                    size="sm"
                    emphasis="subtle"
                    aria-label="Add charge"
                    onClick={() => setAdding(true)}
                  >
                    <IconPlus />
                  </LightIconButton>
                ) : undefined
              }
            >
              {charges.map((charge) =>
                editingId === charge.id ? (
                  <ChargeForm
                    key={charge.id}
                    initial={charge}
                    currency={currency}
                    today={ledger.today}
                    onCancel={() => setEditingId(null)}
                    onSave={async (input) => {
                      await change(() => updateCharge(charge.id, input));
                      setEditingId(null);
                    }}
                  />
                ) : (
                  <ChargeRow
                    key={charge.id}
                    charge={charge}
                    currency={currency}
                    canEdit={canEdit}
                    canDelete={canDelete}
                    onEdit={() => setEditingId(charge.id)}
                    onRemove={() => change(() => removeCharge(charge.id)).catch(fail)}
                  />
                ),
              )}
              {charges.length === 0 && !adding ? (
                <div className={"slatepencil-px_3"}>
                  <Text color="tertiary">Nothing has been charged yet</Text>
                </div>
              ) : null}
              {adding ? (
                <ChargeForm
                  currency={currency}
                  today={ledger.today}
                  onCancel={() => setAdding(false)}
                  onSave={async (input) => {
                    await change(() => createCharges([studentId], input));
                    setAdding(false);
                  }}
                />
              ) : null}
            </DetailSection>

            <DetailSection title="Payments" count={ledger.payments.length}>
              {ledger.payments.map((payment) => (
                <PaymentRow key={payment.id} payment={payment} currency={currency} />
              ))}
              {ledger.payments.length === 0 ? (
                <div className={"slatepencil-px_3"}>
                  <Text color="tertiary">No payments yet</Text>
                </div>
              ) : null}
            </DetailSection>
          </>
        )}
      </SidePanel.Body>
      {canEdit && ledger && mode.kind === "ledger" && balance > 0 ? (
        <SidePanel.Footer>
          <Button variant="solid" color="accent" onClick={() => setMode({ kind: "pay" })}>
            Record payment
          </Button>
        </SidePanel.Footer>
      ) : null}
    </>
  );
}
