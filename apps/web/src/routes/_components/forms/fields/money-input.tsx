import { useEffect, useRef } from "react";

import { Input, InputGroup, Text } from "@repo/ui";

import { currencySymbol } from "@/lib/domain/money";

/** A field for an amount of money, with the currency's sign in front. Reads as text; `parseMoney` turns it into minor units. */
export function MoneyInput({
  label,
  id,
  value,
  currency,
  invalid = false,
  focusOnMount = false,
  disabled = false,
  onValueChange,
}: {
  label: string;
  id?: string;
  value: string;
  currency: string;
  invalid?: boolean;
  focusOnMount?: boolean;
  disabled?: boolean;
  onValueChange: (next: string) => void;
}) {
  const ref = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (focusOnMount) ref.current?.focus();
  }, [focusOnMount]);

  return (
    <InputGroup startElement={<Text color="tertiary">{currencySymbol(currency)}</Text>}>
      <Input
        ref={ref}
        id={id}
        inputMode="decimal"
        autoComplete="off"
        aria-label={label}
        disabled={disabled}
        aria-invalid={invalid || undefined}
        placeholder="0"
        value={value}
        onValueChange={onValueChange}
      />
    </InputGroup>
  );
}
