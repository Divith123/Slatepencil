import { useId, useState } from "react";

import { Button, DatePicker, Input, Text, Form } from "@repo/ui";

import type { NewCharge } from "../../_lib/fees-api";
import { parseMoney, toInputValue } from "@/lib/domain/money";
import type { Charge } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

/** What a person has typed for a charge, before it is checked. */
export interface ChargeDraft {
  name: string;
  amount: string;
  dueDate: string | null;
  discount: string;
  discountNote: string;
}

export const blankDraft = (): ChargeDraft => ({
  name: "",
  amount: "",
  dueDate: null,
  discount: "",
  discountNote: "",
});

const draftOf = (charge: Charge, currency: string): ChargeDraft => ({
  name: charge.name,
  amount: toInputValue(charge.amount, currency),
  dueDate: charge.dueDate,
  discount: charge.discount > 0 ? toInputValue(charge.discount, currency) : "",
  discountNote: charge.discountNote,
});

/** Checks a draft: the charge it describes, or the first thing wrong with it. */
function readDraft(draft: ChargeDraft, currency: string): { input: NewCharge } | { error: string } {
  const name = draft.name.trim();
  if (name === "") return { error: "Give the charge a name." };
  const amount = parseMoney(draft.amount, currency);
  if (amount === null || amount === 0) return { error: "Enter an amount above zero." };
  if (draft.dueDate === null) return { error: "Choose the date it falls due." };
  const discount = draft.discount.trim() === "" ? 0 : parseMoney(draft.discount, currency);
  if (discount === null) return { error: "Enter the discount as an amount." };
  if (discount > amount) return { error: "The discount cannot be more than the amount." };
  return {
    input: {
      name,
      amount,
      dueDate: draft.dueDate,
      discount,
      discountNote: discount > 0 ? draft.discountNote.trim() : "",
    },
  };
}

/**
 * The state of a charge being typed: the draft, the reason it was refused, and `read`, which
 * checks the draft and hands back the charge, or says what is wrong and returns `null`.
 */
export function useChargeDraft(initial: ChargeDraft, currency: string) {
  const [draft, setDraft] = useState(initial);
  const [error, setError] = useState<string | null>(null);

  return {
    error,
    setError,
    fields: {
      draft,
      currency,
      invalid: error !== null && draft.name.trim() === "",
      onChange: (next: ChargeDraft) => {
        setDraft(next);
        setError(null);
      },
    },
    read(): NewCharge | null {
      const result = readDraft(draft, currency);
      if ("error" in result) {
        setError(result.error);
        return null;
      }
      return result.input;
    },
  };
}

/** The fields of a charge: what it is for, how much, when, and any concession. */
export function ChargeFields({
  draft,
  currency,
  invalid,
  onChange,
}: {
  draft: ChargeDraft;
  currency: string;
  /** Marks the name field when the form was refused. */
  invalid: boolean;
  onChange: (next: ChargeDraft) => void;
}) {
  const fieldsId = useId();
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
    >
      <Form.Item field={`${fieldsId}-name`} label="Name">
        <Input
          autoComplete="off"
          aria-label="Charge name"
          aria-invalid={invalid || undefined}
          placeholder="Library fine"
          value={draft.name}
          onValueChange={(name) => onChange({ ...draft, name })}
        />
      </Form.Item>
      <Form.Item field={`${fieldsId}-amount`} label="Amount">
        <MoneyInput
          label="Charge amount"
          currency={currency}
          value={draft.amount}
          onValueChange={(amount) => onChange({ ...draft, amount })}
        />
      </Form.Item>
      <Form.Item field={`${fieldsId}-dueDate`} label="Due date">
        <DatePicker
          dateFormat={dateOrder}
          aria-label="Due date"
          placeholder={datePlaceholder}
          value={draft.dueDate}
          onChange={(dueDate) => onChange({ ...draft, dueDate })}
        />
      </Form.Item>
      <Form.Item field={`${fieldsId}-discount`} label="Discount">
        <MoneyInput
          label="Discount"
          currency={currency}
          value={draft.discount}
          onValueChange={(discount) => onChange({ ...draft, discount })}
        />
      </Form.Item>
      {draft.discount.trim() !== "" ? (
        <Form.Item field={`${fieldsId}-discountNote`} label="Reason">
          <Input
            autoComplete="off"
            aria-label="Reason for the discount"
            placeholder="Sibling, scholarship…"
            value={draft.discountNote}
            onValueChange={(discountNote) => onChange({ ...draft, discountNote })}
          />
        </Form.Item>
      ) : null}
    </div>
  );
}

/** Adds or changes one charge, in a box inside the student's panel. */
export function ChargeForm({
  initial,
  currency,
  today,
  onSave,
  onCancel,
}: {
  initial?: Charge;
  currency: string;
  today: string;
  onSave: (input: NewCharge) => Promise<void>;
  onCancel: () => void;
}) {
  const charge = useChargeDraft(
    initial ? draftOf(initial, currency) : { ...blankDraft(), dueDate: today },
    currency,
  );
  const [busy, runBusy] = useBusy();

  async function submit() {
    const input = charge.read();
    if (!input) return;
    await runBusy(async () => {
      try {
        await onSave(input);
      } catch (failure) {
        charge.setError(
          failure instanceof Error ? failure.message : "That did not work. Try again.",
        );
      }
    });
  }

  return (
    <Form
      layout="horizontal"
      onSubmit={submit}
      noValidate
      className={
        "slatepencil-mx_3 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-py_2"
      }
    >
      <ChargeFields {...charge.fields} />
      {charge.error ? (
        <div className={"slatepencil-px_3"}>
          <Text color="danger" role="alert">
            {charge.error}
          </Text>
        </div>
      ) : null}
      <div
        className={
          "slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2 slatepencil-px_3 slatepencil-pt_1"
        }
      >
        <Button type="button" disabled={busy} onClick={onCancel}>
          Cancel
        </Button>
        <Button type="submit" variant="solid" color="accent" loading={busy}>
          {initial ? "Save" : "Add charge"}
        </Button>
      </div>
    </Form>
  );
}
