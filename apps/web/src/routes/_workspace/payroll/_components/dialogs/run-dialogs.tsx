import { useState } from "react";

import { Field, Input, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";

import { useBusy } from "@/lib/ui/busy";

import { parseMoney, toInputValue } from "@/lib/domain/money";
import type { PayRunSummary } from "@/lib/domain/payroll";
import type { PayRunDetailDto } from "../../_lib/payroll-api";
import { addRunLine, createRun } from "../../_lib/payroll-api";
import { MONTH_OPTIONS } from "../../_lib/types";
import { FormDialog } from "./form-dialog";

/** Adds one hand-made line to one payslip of the draft run. */
export function AddLineDialog({
  runId,
  payslips,
  currency,
  busy,
  onSaved,
  onClose,
}: {
  runId: string;
  payslips: PayRunDetailDto["payslips"];
  currency: string;
  busy: boolean;
  onSaved: (saved: PayRunDetailDto) => void;
  onClose: () => void;
}) {
  const [slipId, setSlipId] = useState<string | null>(null);
  const [kind, setKind] = useState<"earning" | "deduction">("deduction");
  const [label, setLabel] = useState("");
  const [amount, setAmount] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [running, runInner] = useBusy();

  async function save() {
    const parsed = parseMoney(amount, currency);
    if (slipId === null || label.trim() === "" || parsed === null || parsed <= 0) {
      setError("Choose the payslip, and give the line a name and an amount above zero.");
      return;
    }
    await runInner(async () => {
      setError(null);
      try {
        onSaved(await addRunLine(runId, { slipId, kind, label: label.trim(), amount: parsed }));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That line could not be added.");
      }
    });
  }

  return (
    <FormDialog
      title="Add a line"
      description="A line nobody's salary produced: an advance held back, a bonus paid in. Whoever adds one cannot review, approve or post the run."
      submitLabel="Add the line"
      open
      busy={busy || running}
      error={error}
      submitDisabled={slipId === null}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="payroll-runs-view-choice-1">Payslip</Field.Label>
          <OptionSelect
            id="payroll-runs-view-choice-1"
            label="Payslip"
            value={slipId}
            placeholder="Choose a payslip"
            options={payslips.map((one) => ({ value: one.id, label: one.staffName }))}
            onChange={setSlipId}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="payroll-runs-view-choice-2">Kind</Field.Label>
          <OptionSelect
            id="payroll-runs-view-choice-2"
            label="Kind"
            value={kind}
            options={[
              { value: "deduction", label: "Held back" },
              { value: "earning", label: "Paid in" },
            ]}
            onChange={(next) => setKind(next === "earning" ? "earning" : "deduction")}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="line-label">Name</Field.Label>
          <Input
            id="line-label"
            value={label}
            onValueChange={setLabel}
            maxLength={60}
            placeholder="Salary advance"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="line-amount">{`Amount (${currency})`}</Field.Label>
          <Input
            id="line-amount"
            inputMode="decimal"
            value={amount}
            onValueChange={setAmount}
            placeholder={toInputValue(0, currency)}
          />
        </Field.Root>
      </div>
    </FormDialog>
  );
}

/** Prepares one month: the payslips are drawn the moment it is made. */
export function PrepareDialog({
  existing,
  onSaved,
  onClose,
}: {
  existing: PayRunSummary[];
  onSaved: (saved: PayRunDetailDto) => void;
  onClose: () => void;
}) {
  const [now] = useState(() => new Date());
  const [year, setYear] = useState<string | null>(String(now.getUTCFullYear()));
  const [month, setMonth] = useState<string | null>(String(now.getUTCMonth() + 1));
  const [error, setError] = useState<string | null>(null);
  const [running, runInner] = useBusy();

  const years = [now.getUTCFullYear() - 1, now.getUTCFullYear(), now.getUTCFullYear() + 1].map(
    (one) => ({ value: String(one), label: String(one) }),
  );
  const taken = new Set(existing.map((one) => `${one.year}-${one.month}`));

  async function prepare() {
    if (year === null || month === null) return;
    await runInner(async () => {
      setError(null);
      try {
        onSaved(await createRun(Number(year), Number(month)));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That month could not be prepared.");
      }
    });
  }

  return (
    <FormDialog
      title="Prepare a run"
      description="The month's payslips are drawn from the salaries on file and the approved leave taken."
      submitLabel="Prepare"
      open
      busy={running}
      error={error}
      submitDisabled={
        year === null || month === null || taken.has(`${Number(year)}-${Number(month)}`)
      }
      onSubmit={() => void prepare()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="payroll-runs-view-choice-3">Month</Field.Label>
          <OptionSelect
            id="payroll-runs-view-choice-3"
            label="Month"
            value={month}
            options={MONTH_OPTIONS}
            onChange={setMonth}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="payroll-runs-view-choice-4">Year</Field.Label>
          <OptionSelect
            id="payroll-runs-view-choice-4"
            label="Year"
            value={year}
            options={years}
            onChange={setYear}
          />
        </Field.Root>
        {year !== null && month !== null && taken.has(`${Number(year)}-${Number(month)}`) ? (
          <Text color="danger">That month has a run already.</Text>
        ) : null}
      </div>
    </FormDialog>
  );
}
