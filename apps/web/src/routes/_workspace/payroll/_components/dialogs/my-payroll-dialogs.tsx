import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

import { useState } from "react";

import { DatePicker, Field, Input, Textarea } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";

import { useBusy } from "@/lib/ui/busy";

import { parseMoney } from "@/lib/domain/money";
import type { MyPayrollDto } from "../../_lib/payroll-api";
import { askForLeave, fileMyClaim } from "../../_lib/payroll-api";

import { FormDialog } from "./form-dialog";

/** Asks for time away for yourself, of one of the kinds your year still carries. */
export function LeaveAskDialog({
  types,
  today,
  busy,
  onSaved,
  onClose,
}: {
  types: { id: string; name: string }[];
  today: string;
  busy: boolean;
  onSaved: (next: MyPayrollDto) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const [typeId, setTypeId] = useState<string | null>(null);
  const [from, setFrom] = useState<string | null>(null);
  const [to, setTo] = useState<string | null>(null);
  const [reason, setReason] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [running, runInner] = useBusy();

  async function save() {
    if (typeId === null || from === null || to === null || from > to) {
      setError("Choose the kind and the days, with the last day after the first.");
      return;
    }
    await runInner(async () => {
      setError(null);
      try {
        onSaved(await askForLeave({ typeId, from, to, reason: reason.trim() }));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That ask could not be sent.");
      }
    });
  }

  return (
    <FormDialog
      title="Ask for time away"
      submitLabel="Send the ask"
      open
      busy={busy || running}
      error={error}
      submitDisabled={typeId === null || from === null || to === null}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="payroll-my-view-choice-1">Kind of leave</Field.Label>
          <OptionSelect
            id="payroll-my-view-choice-1"
            label="Kind of leave"
            value={typeId}
            placeholder="Choose a kind"
            options={types.map((one) => ({ value: one.id, label: one.name }))}
            onChange={setTypeId}
          />
        </Field.Root>
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3 smDown:slatepencil-grid-tc_1fr"
          }
        >
          <Field.Root>
            <Field.Label htmlFor="my-leave-from">From</Field.Label>
            <DatePicker
              dateFormat={dateOrder}
              placeholder={datePlaceholder}
              id="my-leave-from"
              value={from}
              onChange={setFrom}
              minDate={today}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="my-leave-to">To</Field.Label>
            <DatePicker
              dateFormat={dateOrder}
              placeholder={datePlaceholder}
              id="my-leave-to"
              value={to}
              onChange={setTo}
              minDate={from ?? today}
            />
          </Field.Root>
        </div>
        <Field.Root>
          <Field.Label htmlFor="my-leave-reason">Why, if you would like to say</Field.Label>
          <Textarea id="my-leave-reason" value={reason} onValueChange={setReason} maxLength={300} />
        </Field.Root>
      </div>
    </FormDialog>
  );
}

/** Files one claim of your own. */
export function MyClaimDialog({
  currency,
  today,
  busy,
  onSaved,
  onClose,
}: {
  currency: string;
  today: string;
  busy: boolean;
  onSaved: (next: MyPayrollDto) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const [date, setDate] = useState<string | null>(null);
  const [label, setLabel] = useState("");
  const [amount, setAmount] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [running, runInner] = useBusy();

  async function save() {
    const parsed = parseMoney(amount, currency);
    if (date === null || label.trim() === "" || parsed === null || parsed <= 0) {
      setError("Give the claim a day, a name and an amount above zero.");
      return;
    }
    await runInner(async () => {
      setError(null);
      try {
        onSaved(await fileMyClaim({ date, label: label.trim(), amount: parsed }));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That claim could not be filed.");
      }
    });
  }

  return (
    <FormDialog
      title="File a claim"
      description="Money you paid for work yourself and are owed back. The office decides it, and a pay run settles it."
      submitLabel="File the claim"
      open
      busy={busy || running}
      error={error}
      submitDisabled={date === null}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="my-claim-date">Spent on</Field.Label>
          <DatePicker
            dateFormat={dateOrder}
            placeholder={datePlaceholder}
            id="my-claim-date"
            value={date}
            onChange={setDate}
            maxDate={today}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="my-claim-label">What for</Field.Label>
          <Input
            id="my-claim-label"
            value={label}
            onValueChange={setLabel}
            maxLength={120}
            placeholder="Lab supplies"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="my-claim-amount">{`Amount (${currency})`}</Field.Label>
          <Input
            id="my-claim-amount"
            inputMode="decimal"
            value={amount}
            onValueChange={setAmount}
          />
        </Field.Root>
      </div>
    </FormDialog>
  );
}
