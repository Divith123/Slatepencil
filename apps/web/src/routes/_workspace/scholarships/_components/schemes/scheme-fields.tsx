import { useMemo } from "react";

import { schemeProblems, SCHOLARSHIP_LIMITS } from "@/lib/domain/scholarships";
import { DatePicker, Field, Input, InputGroup, SegmentedControl, Text, Textarea } from "@repo/ui";

import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { useCurrency } from "@/lib/format/currency-context";
import { toInput, type SchemeDraft } from "../../_lib/scheme-draft";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

const KINDS = [
  { value: "percent", label: "A share of each fee" },
  { value: "fixed", label: "A fixed sum" },
] as const;

/** What is wrong with a draft, in words; empty when it may be saved. */
export function useDraftProblems(draft: SchemeDraft): string[] {
  const currency = useCurrency();
  return useMemo(() => schemeProblems(toInput(draft, currency)), [draft, currency]);
}

/**
 * The fields of a scholarship. `locked` holds what an award in force was worked out under (what it
 * gives, which fees it touches and the days it covers), which can no longer change.
 */
export function SchemeFields({
  idPrefix,
  draft,
  locked,
  onChange,
}: {
  idPrefix: string;
  draft: SchemeDraft;
  locked: boolean;
  onChange: (patch: Partial<SchemeDraft>) => void;
}) {
  const currency = useCurrency();
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const stack = "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4";

  return (
    <div className={stack}>
      <Field.Root>
        <Field.Label htmlFor={`${idPrefix}-name`}>Name</Field.Label>
        <Input
          id={`${idPrefix}-name`}
          value={draft.name}
          maxLength={SCHOLARSHIP_LIMITS.name}
          autoComplete="off"
          placeholder="e.g. Merit award"
          onValueChange={(name) => onChange({ name })}
        />
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor={`${idPrefix}-funder`}>Paid for by</Field.Label>
        <Input
          id={`${idPrefix}-funder`}
          value={draft.funder}
          maxLength={SCHOLARSHIP_LIMITS.funder}
          autoComplete="off"
          placeholder="The institution's own budget, a trust, a donor"
          onValueChange={(funder) => onChange({ funder })}
        />
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor={`${idPrefix}-eligibility`}>Who qualifies</Field.Label>
        <Textarea
          id={`${idPrefix}-eligibility`}
          resize="auto"
          maxRows={6}
          maxLength={SCHOLARSHIP_LIMITS.text}
          placeholder="What whoever reviews an application checks it against"
          value={draft.eligibility}
          onValueChange={(eligibility) => onChange({ eligibility })}
        />
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor={`${idPrefix}-description`}>Notes</Field.Label>
        <Textarea
          id={`${idPrefix}-description`}
          resize="auto"
          maxRows={6}
          maxLength={SCHOLARSHIP_LIMITS.text}
          value={draft.description}
          onValueChange={(description) => onChange({ description })}
        />
      </Field.Root>

      {locked ? (
        <Text color="tertiary">
          Awards are in force under this scholarship, so what it gives, which fees it touches and
          the days it covers are fixed. Close it and start another to change them.
        </Text>
      ) : null}

      <Field.Root>
        <Field.Label render={<span id={`${idPrefix}-kind`} />} nativeLabel={false}>
          What it gives
        </Field.Label>
        <SegmentedControl
          aria-labelledby={`${idPrefix}-kind`}
          value={draft.kind}
          disabled={locked}
          onValueChange={(kind) => onChange({ kind })}
          options={KINDS}
        />
      </Field.Root>
      {draft.kind === "percent" ? (
        <Field.Root>
          <Field.Label htmlFor={`${idPrefix}-percent`}>Share taken off each fee</Field.Label>
          <InputGroup endElement={<Text color="tertiary">%</Text>}>
            <Input
              id={`${idPrefix}-percent`}
              inputMode="decimal"
              autoComplete="off"
              placeholder="50"
              disabled={locked}
              value={draft.percent}
              onValueChange={(percent) => onChange({ percent })}
            />
          </InputGroup>
        </Field.Root>
      ) : (
        <Field.Root>
          <Field.Label htmlFor={`${idPrefix}-amount`}>Sum taken off in all</Field.Label>
          <MoneyInput
            id={`${idPrefix}-amount`}
            label="Sum taken off in all"
            currency={currency}
            value={draft.amount}
            disabled={locked}
            onValueChange={(amount) => onChange({ amount })}
          />
          <Field.Description>
            It goes on the fees in the order they fall due, until it is used up.
          </Field.Description>
        </Field.Root>
      )}

      <Field.Root>
        <Field.Label htmlFor={`${idPrefix}-charges`}>Fees it touches</Field.Label>
        <Input
          id={`${idPrefix}-charges`}
          autoComplete="off"
          placeholder="Any fee"
          disabled={locked}
          value={draft.chargeNames}
          onValueChange={(chargeNames) => onChange({ chargeNames })}
        />
        <Field.Description>
          Separate the names of fees with commas, such as Tuition, Hostel. Leave empty for any fee.
        </Field.Description>
      </Field.Root>

      <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
        <Field.Root>
          <Field.Label htmlFor={`${idPrefix}-from`}>Fees falling due from</Field.Label>
          <DatePicker
            id={`${idPrefix}-from`}
            dateFormat={dateOrder}
            weekStartsOn={1}
            placeholder={datePlaceholder}
            disabled={locked}
            value={draft.validFrom}
            onChange={(validFrom) => onChange({ validFrom })}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor={`${idPrefix}-to`}>Until</Field.Label>
          <DatePicker
            id={`${idPrefix}-to`}
            dateFormat={dateOrder}
            weekStartsOn={1}
            placeholder={datePlaceholder}
            disabled={locked}
            value={draft.validTo}
            onChange={(validTo) => onChange({ validTo })}
          />
        </Field.Root>
      </div>

      <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
        <Field.Root>
          <Field.Label htmlFor={`${idPrefix}-budget`}>Budget</Field.Label>
          <MoneyInput
            id={`${idPrefix}-budget`}
            label="Budget"
            currency={currency}
            value={draft.budget}
            onValueChange={(budget) => onChange({ budget })}
          />
          <Field.Description>The most it may take off fees. Empty for no limit.</Field.Description>
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor={`${idPrefix}-seats`}>Awards at once</Field.Label>
          <Input
            id={`${idPrefix}-seats`}
            inputMode="numeric"
            autoComplete="off"
            placeholder="No limit"
            value={draft.seats}
            onValueChange={(seats) => onChange({ seats })}
          />
          <Field.Description>The most awards in force together.</Field.Description>
        </Field.Root>
      </div>
    </div>
  );
}
