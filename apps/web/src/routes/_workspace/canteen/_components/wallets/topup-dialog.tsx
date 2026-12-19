import { useEffect, useRef, useState } from "react";

import { Button, Dialog, Field, Input, Text } from "@repo/ui";

import {
  CANTEEN_LIMITS,
  TOPUP_METHODS,
  TOPUP_METHOD_LABELS,
  type TopupMethod,
  type TopupResultDto,
} from "@/lib/domain/canteen";
import { parseMoney } from "@/lib/domain/money";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StudentField } from "@/routes/_components/forms/fields/student-field";
import { useCurrency } from "@/lib/format/currency-context";
import { useBusy } from "@/lib/ui/busy";
import { topUp } from "../../_lib/canteen-api";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";
import type { StudentSummary } from "@/lib/directory/students";

/**
 * Putting money into a wallet that was paid for at the counter. With no one given, it asks who it
 * is for first. The request carries an id made when the dialog opened, so pressing the button
 * twice, or a retry after a dropped connection, is one top-up and not two.
 */
export function TopupDialog({
  open,
  pupil,
  onClose,
  onDone,
}: {
  open: boolean;
  pupil: { studentId: string; name: string } | null;
  onClose: () => void;
  onDone: (result: TopupResultDto) => void;
}) {
  const currency = useCurrency();
  const [picked, setPicked] = useState<StudentSummary | null>(null);
  const [amount, setAmount] = useState("");
  const [method, setMethod] = useState<TopupMethod>("cash");
  const [reference, setReference] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const requestId = useRef("");

  useEffect(() => {
    if (!open) return;
    requestId.current = crypto.randomUUID();
    setPicked(null);
    setAmount("");
    setMethod("cash");
    setReference("");
    setError(null);
  }, [open]);

  const target = pupil ?? (picked ? { studentId: picked.id, name: fullName(picked) } : null);

  async function save() {
    if (!target) return;
    const minor = parseMoney(amount, currency);
    if (minor === null || minor <= 0) return setError("Enter the amount that was paid.");
    if (minor > CANTEEN_LIMITS.maxAmount) return setError("That is more than one top-up may be.");
    await runBusy(async () => {
      setError(null);
      try {
        const result = await topUp({
          studentId: target.studentId,
          amount: minor,
          method,
          reference: reference.trim() || undefined,
          clientRequestId: requestId.current,
        });
        onDone(result);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The money could not be added.");
      }
    });
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => !next && !busy && onClose()}
      disablePointerDismissal
    >
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Add money</Dialog.Title>
          <Dialog.Description>
            {target
              ? `For ${target.name}. Add only what has been paid.`
              : "Add only what has been paid."}
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            {pupil === null ? (
              <StudentField id="topup-student" value={picked} onChange={setPicked} />
            ) : null}
            <Field.Root>
              <Field.Label htmlFor="topup-amount">Amount paid</Field.Label>
              <MoneyInput
                id="topup-amount"
                label="Amount paid"
                currency={currency}
                invalid={error !== null}
                focusOnMount
                value={amount}
                onValueChange={(next) => {
                  setAmount(next);
                  setError(null);
                }}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="topup-method">How it was paid</Field.Label>
              <OptionSelect
                id="topup-method"
                value={method}
                options={TOPUP_METHODS.map((one) => ({
                  value: one,
                  label: TOPUP_METHOD_LABELS[one],
                }))}
                onChange={(next) => setMethod((next as TopupMethod | null) ?? "cash")}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="topup-reference">Reference (optional)</Field.Label>
              <Input
                id="topup-reference"
                value={reference}
                onValueChange={setReference}
                maxLength={CANTEEN_LIMITS.referenceMax}
                placeholder="A receipt or transaction number"
              />
            </Field.Root>
            {error ? (
              <Text color="danger" role="alert">
                {error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Button disabled={busy} onClick={onClose} type="button">
            Cancel
          </Button>
          <Button
            loading={busy}
            disabled={target === null}
            onClick={() => void save()}
            type="button"
            variant="solid"
            color="accent"
          >
            Add money
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
