import { useEffect, useState } from "react";

import { Button, Dialog, Field, SegmentedControl, Text, Textarea } from "@repo/ui";

import { CANTEEN_LIMITS } from "@/lib/domain/canteen";
import { parseMoney, toInputValue } from "@/lib/domain/money";

import { useCurrency } from "@/lib/format/currency-context";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

/**
 * Putting a balance right by hand: more in the wallet, or less. It is the only way money moves
 * with no order or payment behind it, so a reason is required and is written on the ledger line.
 */
export function AdjustDialog({
  open,
  busy,
  name,
  error,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  name: string;
  error: string | null;
  onSubmit: (delta: number, reason: string) => void;
  onClose: () => void;
}) {
  const currency = useCurrency();
  const [way, setWay] = useState<"in" | "out">("in");
  const [amount, setAmount] = useState("");
  const [reason, setReason] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setWay("in");
    setAmount("");
    setReason("");
    setProblem(null);
  }, [open]);

  function submit() {
    const minor = parseMoney(amount, currency);
    if (minor === null || minor <= 0) return setProblem("Enter the amount to put right.");
    if (minor > CANTEEN_LIMITS.maxAmount)
      return setProblem("That is more than one correction may be.");
    onSubmit(way === "in" ? minor : -minor, reason.trim());
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => !next && !busy && onClose()}
      disablePointerDismissal
    >
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Correct the balance</Dialog.Title>
          <Dialog.Description>{`For ${name}. Use this only to put right a mistake; money paid at the counter goes in with Add money.`}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <SegmentedControl
              aria-label="Put money in or take it out"
              value={way}
              onValueChange={(next) => setWay(next === "out" ? "out" : "in")}
              options={[
                { value: "in", label: "Put money in" },
                { value: "out", label: "Take money out" },
              ]}
            />
            <Field.Root>
              <Field.Label htmlFor="adjust-amount">Amount</Field.Label>
              <MoneyInput
                id="adjust-amount"
                label="Amount"
                currency={currency}
                invalid={problem !== null}
                focusOnMount
                value={amount}
                onValueChange={(next) => {
                  setAmount(next);
                  setProblem(null);
                }}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="adjust-reason">Why</Field.Label>
              <Textarea
                id="adjust-reason"
                resize="auto"
                maxRows={4}
                maxLength={CANTEEN_LIMITS.noteMax}
                value={reason}
                onValueChange={setReason}
              />
            </Field.Root>
            {problem || error ? (
              <Text color="danger" role="alert">
                {problem ?? error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={reason.trim().length < 3}
            onClick={submit}
          >
            Correct the balance
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}

/** The most someone may spend in a day. Leaving the amount empty takes the limit away. */
export function LimitDialog({
  open,
  busy,
  name,
  current,
  error,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  name: string;
  current: number | null;
  error: string | null;
  onSubmit: (limit: number | null) => void;
  onClose: () => void;
}) {
  const currency = useCurrency();
  const [amount, setAmount] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setAmount(current === null ? "" : toInputValue(current, currency));
    setProblem(null);
  }, [open, current, currency]);

  function submit() {
    if (amount.trim() === "") return onSubmit(null);
    const minor = parseMoney(amount, currency);
    if (minor === null || minor <= 0)
      return setProblem("Enter an amount above nothing, or leave it empty for no limit.");
    onSubmit(minor);
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => !next && !busy && onClose()}
      disablePointerDismissal
    >
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Daily limit</Dialog.Title>
          <Dialog.Description>{`The most ${name} can spend in a day. Leave it empty for no limit.`}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Field.Root>
              <Field.Label htmlFor="limit-amount">Most per day</Field.Label>
              <MoneyInput
                id="limit-amount"
                label="Most per day"
                currency={currency}
                invalid={problem !== null}
                focusOnMount
                value={amount}
                onValueChange={(next) => {
                  setAmount(next);
                  setProblem(null);
                }}
              />
            </Field.Root>
            {problem || error ? (
              <Text color="danger" role="alert">
                {problem ?? error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button variant="solid" color="accent" loading={busy} onClick={submit}>
            Save
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
