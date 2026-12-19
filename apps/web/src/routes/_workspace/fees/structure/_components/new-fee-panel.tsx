import { useEffect, useRef, useState } from "react";

import { DatePicker, DetailSection, Input, Text, Form } from "@repo/ui";

import { ClassChecklist } from "@/routes/_components/forms/fields/class-checklist";
import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { counted, lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { createFeeItems } from "../../_lib/fees-api";
import { parseMoney } from "@/lib/domain/money";
import type { FeeItem } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";
import type { SchoolClass } from "@/lib/directory/classes";

type Scope = "all" | "classes";

/**
 * Adds a line to the fee structure. A fee can cover every student, or be added in one go to as
 * many classes as share it, so a school does not key the same tuition in twelve times.
 */
export function NewFeePanel({
  classes,
  currency,
  onCreated,
  onClose,
}: {
  classes: SchoolClass[];
  currency: string;
  onCreated: (items: FeeItem[]) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const terms = useTerms();
  const [name, setName] = useState("");
  const [amount, setAmount] = useState("");
  const [dueDate, setDueDate] = useState<string | null>(null);
  const [scope, setScope] = useState<Scope>(classes.length > 0 ? "classes" : "all");
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const nameRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    nameRef.current?.focus();
  }, []);

  const count = scope === "classes" ? picked.size : 1;

  async function submit() {
    const minor = parseMoney(amount, currency);
    if (name.trim() === "") return setError("Give the fee a name.");
    if (minor === null || minor === 0) return setError("Enter an amount above zero.");
    if (dueDate === null) return setError("Choose the date it falls due.");
    if (scope === "classes" && picked.size === 0)
      return setError(`Choose at least one ${lower(terms.group.one)}.`);
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createFeeItems({
            name: name.trim(),
            amount: minor,
            dueDate,
            ...(scope === "classes" ? { classIds: [...picked] } : {}),
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The fee could not be added.");
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title="New fee"
      submitLabel={
        scope === "classes" && count > 1 ? `Add to ${counted(count, terms.group)}` : "Add fee"
      }
      busy={busy}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="fee-name" label="Name">
          <Input
            ref={nameRef}
            autoComplete="off"
            aria-label="Fee name"
            placeholder={terms.feeExample}
            value={name}
            onValueChange={(next) => {
              setName(next);
              if (error) setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="fee-amount" label="Amount">
          <MoneyInput
            label="Fee amount"
            currency={currency}
            value={amount}
            onValueChange={(next) => {
              setAmount(next);
              if (error) setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="fee-dueDate" label="Due date">
          <DatePicker
            dateFormat={dateOrder}
            aria-label="Due date"
            placeholder={datePlaceholder}
            value={dueDate}
            onChange={setDueDate}
          />
        </Form.Item>
        <Form.Item field="fee-scope" label="Applies to">
          <OptionSelect
            label="Applies to"
            value={scope}
            options={[
              { value: "classes", label: `Chosen ${lower(terms.group.many)}` },
              { value: "all", label: `Every ${lower(terms.person.one)}` },
            ]}
            onChange={(next) => next && setScope(next as Scope)}
          />
        </Form.Item>
      </div>

      {scope === "classes" ? (
        <DetailSection title={terms.group.many} count={picked.size}>
          {classes.length === 0 ? (
            <div className={"slatepencil-px_3"}>
              <Text color="tertiary">
                Add {lower(terms.group.many)} first, or make this fee apply to every{" "}
                {lower(terms.person.one)}.
              </Text>
            </div>
          ) : (
            <ClassChecklist
              classes={classes}
              picked={picked}
              onChange={(next) => {
                setPicked(next);
                setError(null);
              }}
            />
          )}
        </DetailSection>
      ) : null}
    </FormPanel>
  );
}
