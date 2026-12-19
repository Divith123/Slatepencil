import { useRef, useState } from "react";

import {
  Checkbox,
  DatePicker,
  DetailSection,
  Input,
  OverflowingTextWithTooltip,
  Text,
  Form,
} from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useFormatDate } from "@/lib/time/date-format-context";
import { recordPayment } from "../../_lib/fees-api";
import { formatMoney, parseMoney, toInputValue } from "@/lib/domain/money";
import {
  METHODS,
  METHOD_LABELS,
  type Charge,
  type PaymentMethod,
  type Receipt,
} from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

const total = (charges: Charge[]) => charges.reduce((sum, charge) => sum + charge.balance, 0);

/**
 * Takes a payment from a student. The charges still owing are listed with a tick each, all ticked
 * to begin with; the amount starts as what they add up to and can be lowered for a part payment.
 * Money settles the oldest dues first.
 */
export function PaymentForm({
  studentId,
  charges,
  currency,
  today,
  onRecorded,
  onClose,
}: {
  studentId: string;
  /** The charges that still owe something. */
  charges: Charge[];
  currency: string;
  today: string;
  onRecorded: (receipt: Receipt) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const formatDate = useFormatDate();
  const [picked, setPicked] = useState<ReadonlySet<string>>(
    () => new Set(charges.map((charge) => charge.id)),
  );
  const [amount, setAmount] = useState(() => toInputValue(total(charges), currency));
  const [amountTyped, setAmountTyped] = useState(false);
  const [method, setMethod] = useState<PaymentMethod>("cash");
  const [paidOn, setPaidOn] = useState<string | null>(today);
  const [reference, setReference] = useState("");
  const [note, setNote] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  // One id per attempt: a second click while the first is still in flight records nothing twice.
  const attempt = useRef<string | null>(null);

  const chosen = charges.filter((charge) => picked.has(charge.id));
  const owed = total(chosen);
  const minor = parseMoney(amount, currency);

  function toggle(chargeId: string) {
    const next = new Set(picked);
    if (next.has(chargeId)) next.delete(chargeId);
    else next.add(chargeId);
    setPicked(next);
    // Until the amount is typed by hand it follows what is ticked.
    if (!amountTyped) {
      setAmount(toInputValue(total(charges.filter((charge) => next.has(charge.id))), currency));
    }
    setError(null);
  }

  async function submit() {
    if (chosen.length === 0) return setError("Tick at least one charge to pay towards.");
    if (minor === null || minor === 0) return setError("Enter the amount received.");
    if (minor > owed) {
      return setError(`That is more than the ${formatMoney(owed, currency)} due on these charges.`);
    }
    if (paidOn === null) return setError("Choose the date it was paid.");
    await runBusy(async () => {
      setError(null);
      attempt.current ??= crypto.randomUUID();
      try {
        const receipt = await recordPayment({
          studentId,
          amount: minor,
          method,
          paidOn,
          reference: reference.trim(),
          note: note.trim(),
          chargeIds: chosen.map((charge) => charge.id),
          clientRequestId: attempt.current,
        });
        attempt.current = null;
        onRecorded(receipt);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The payment could not be recorded.");
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title="Record payment"
      submitLabel={minor ? `Record ${formatMoney(minor, currency)}` : "Record payment"}
      busy={busy}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="payment-amount" label="Amount">
          <MoneyInput
            label="Amount received"
            currency={currency}
            invalid={error !== null}
            focusOnMount
            value={amount}
            onValueChange={(next) => {
              setAmount(next);
              setAmountTyped(true);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="payment-method" label="Method">
          <OptionSelect
            label="Payment method"
            value={method}
            options={METHODS.map((value) => ({ value, label: METHOD_LABELS[value] }))}
            onChange={(next) => next && setMethod(next as PaymentMethod)}
          />
        </Form.Item>
        <Form.Item field="payment-paidOn" label="Paid on">
          <DatePicker
            dateFormat={dateOrder}
            aria-label="Date paid"
            placeholder={datePlaceholder}
            maxDate={today}
            value={paidOn}
            onChange={setPaidOn}
          />
        </Form.Item>
        <Form.Item field="payment-reference" label="Reference">
          <Input
            autoComplete="off"
            aria-label="Cheque or transaction number"
            placeholder="Cheque or transaction no."
            value={reference}
            onValueChange={setReference}
          />
        </Form.Item>
        <Form.Item field="payment-note" label="Note">
          <Input
            autoComplete="off"
            aria-label="Note on the receipt"
            placeholder="Optional"
            value={note}
            onValueChange={setNote}
          />
        </Form.Item>
      </div>

      <DetailSection title="Pay towards" count={charges.length}>
        {charges.map((charge) => (
          <div
            key={charge.id}
            className={
              "slatepencil-px_3 slatepencil-py_1 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter"
            }
          >
            <Checkbox
              className={"slatepencil-w_100%"}
              checked={picked.has(charge.id)}
              onCheckedChange={() => toggle(charge.id)}
            >
              <span
                className={
                  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
                }
              >
                <span
                  className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}
                >
                  <Text render={<span className={"slatepencil-min-w_0px"} />} weight="medium">
                    <OverflowingTextWithTooltip text={charge.name} />
                  </Text>
                  <Text render={<span />} color="tertiary">
                    Due {formatDate(charge.dueDate)}
                  </Text>
                </span>
                <Text render={<span />}>{formatMoney(charge.balance, currency)}</Text>
              </span>
            </Checkbox>
          </div>
        ))}
        <div className={"slatepencil-px_3"}>
          <Text color="tertiary">Money goes to the oldest dues first.</Text>
        </div>
      </DetailSection>
    </FormPanel>
  );
}
