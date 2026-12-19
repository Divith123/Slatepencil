import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

import { useId, useState } from "react";

import { AnimatedGroup, Button, DatePicker, Field, Input } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";

import { useBusy } from "@/lib/ui/busy";

import { parseMoney, toInputValue } from "@/lib/domain/money";
import type { CurrentSalary } from "@/lib/domain/payroll";
import { createSalary } from "../../_lib/payroll-api";
import type { StaffOption } from "../../_lib/payroll-api";
import { FormDialog } from "./form-dialog";

interface ComponentForm {
  id: string;
  kind: "allowance" | "deduction";
  label: string;
  amount: string;
}

/** Sets what a person is paid from a day on: the basic pay, allowances on top and deductions held back. */
export function SalaryDialog({
  currency,
  people,
  onSaved,
  onClose,
}: {
  currency: string;
  people: StaffOption[];
  onSaved: (saved: { staff: CurrentSalary[] }) => void;
  onClose: () => void;
}) {
  const formId = useId();
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const [staffId, setStaffId] = useState<string | null>(null);
  const [effectiveFrom, setEffectiveFrom] = useState<string | null>(null);
  const [basic, setBasic] = useState("");
  const [bankName, setBankName] = useState("");
  const [bankAccount, setBankAccount] = useState("");
  const [components, setComponents] = useState<ComponentForm[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [running, runInner] = useBusy();

  function updateComponent(
    id: string,
    patch: Partial<Pick<ComponentForm, "kind" | "label" | "amount">>,
  ) {
    setComponents((rows) => rows.map((row) => (row.id === id ? { ...row, ...patch } : row)));
  }

  async function save() {
    const basicAmount = parseMoney(basic, currency);
    if (staffId === null || effectiveFrom === null || basicAmount === null || basicAmount < 0) {
      setError("Choose the person, the day it starts and a basic pay of zero or more.");
      return;
    }
    const parts: { kind: "allowance" | "deduction"; label: string; amount: number }[] = [];
    for (const one of components) {
      const amount = parseMoney(one.amount, currency);
      if (one.label.trim() === "" || amount === null || amount <= 0) {
        setError("Give every component a name and an amount above zero.");
        return;
      }
      parts.push({ kind: one.kind, label: one.label.trim(), amount });
    }
    await runInner(async () => {
      setError(null);
      try {
        const saved = await createSalary({
          staffId,
          effectiveFrom,
          basicAmount,
          bankName: bankName.trim(),
          bankAccount: bankAccount.trim(),
          components: parts,
        });
        onSaved(saved);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That salary could not be saved.");
      }
    });
  }

  return (
    <FormDialog
      title="New salary"
      description="What one person is paid, from a day on. The version that stands today is the one a pay run reads."
      submitLabel="Save"
      open
      busy={running}
      error={error}
      submitDisabled={staffId === null || effectiveFrom === null}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="payroll-structures-view-choice-1">Person</Field.Label>
          <OptionSelect
            id="payroll-structures-view-choice-1"
            label="Person"
            value={staffId}
            placeholder="Choose a person"
            options={people.map((one) => ({
              value: one.id,
              label: one.detail ? `${one.name} (${one.detail})` : one.name,
            }))}
            onChange={setStaffId}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="salary-from">Effective from</Field.Label>
          <DatePicker
            dateFormat={dateOrder}
            placeholder={datePlaceholder}
            id="salary-from"
            value={effectiveFrom}
            onChange={setEffectiveFrom}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="salary-basic">{`Basic pay (${currency})`}</Field.Label>
          <Input
            id="salary-basic"
            inputMode="decimal"
            value={basic}
            onValueChange={setBasic}
            placeholder={toInputValue(0, currency)}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="salary-bank">Bank name</Field.Label>
          <Input id="salary-bank" value={bankName} onValueChange={setBankName} maxLength={60} />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="salary-account">Bank account</Field.Label>
          <Input
            id="salary-account"
            value={bankAccount}
            onValueChange={setBankAccount}
            maxLength={40}
          />
        </Field.Root>
        <AnimatedGroup.Root>
          {components.map((one) => (
            <AnimatedGroup.Item
              key={one.id}
              className={
                "slatepencil-d_grid slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) slatepencil-ai_end slatepencil-gap_3 smDown:slatepencil-grid-tc_minmax(0,_1fr)"
              }
            >
              <Field.Root>
                <Field.Label htmlFor={`${formId}-${one.id}-kind`}>Component type</Field.Label>
                <OptionSelect
                  id={`${formId}-${one.id}-kind`}
                  value={one.kind}
                  options={[
                    { value: "allowance", label: "Allowance" },
                    { value: "deduction", label: "Deduction" },
                  ]}
                  onChange={(kind) =>
                    updateComponent(one.id, {
                      kind: kind === "deduction" ? "deduction" : "allowance",
                    })
                  }
                />
              </Field.Root>
              <Field.Root>
                <Field.Label htmlFor={`${formId}-${one.id}-name`}>Component name</Field.Label>
                <Input
                  id={`${formId}-${one.id}-name`}
                  value={one.label}
                  onValueChange={(label) => updateComponent(one.id, { label })}
                  maxLength={60}
                />
              </Field.Root>
              <Field.Root>
                <Field.Label
                  htmlFor={`${formId}-${one.id}-amount`}
                >{`Component amount (${currency})`}</Field.Label>
                <Input
                  id={`${formId}-${one.id}-amount`}
                  inputMode="decimal"
                  value={one.amount}
                  onValueChange={(amount) => updateComponent(one.id, { amount })}
                  placeholder={toInputValue(0, currency)}
                />
              </Field.Root>
              <Button
                type="button"
                variant="ghost"
                color="danger"
                disabled={running}
                className={"slatepencil-justify-self_end"}
                onClick={() => setComponents((rows) => rows.filter((row) => row.id !== one.id))}
              >
                Remove
              </Button>
            </AnimatedGroup.Item>
          ))}
        </AnimatedGroup.Root>
        <Button
          size="sm"
          variant="ghost"
          type="button"
          disabled={running}
          onClick={() =>
            setComponents((rows) => [
              ...rows,
              { id: crypto.randomUUID(), kind: "allowance", label: "", amount: "" },
            ])
          }
        >
          Add a component
        </Button>
      </div>
    </FormDialog>
  );
}
