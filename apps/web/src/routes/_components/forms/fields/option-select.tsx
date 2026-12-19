import type { ComponentProps } from "react";

import { Select } from "@repo/ui";

const NONE = "__none__";

export interface SelectOption {
  value: string;
  label: string;
  /** Shown but not choosable, for example a teacher who is busy then. */
  disabled?: boolean;
}

/**
 * A choice from a short list. Give `noneLabel` to add an entry that clears the choice, reported
 * as `null`. Name it with `label`, or with `id` when a separate label points at it.
 */
export function OptionSelect({
  label,
  id,
  value,
  options,
  noneLabel,
  placeholder,
  size = "md",
  disabled = false,
  defaultOpen = false,
  popupProps,
  onOpenChange,
  onChange,
}: {
  label?: string;
  id?: string;
  value: string | null;
  options: readonly SelectOption[];
  noneLabel?: string;
  placeholder?: string;
  size?: "sm" | "md";
  disabled?: boolean;
  defaultOpen?: boolean;
  popupProps?: ComponentProps<typeof Select.Popup>;
  onOpenChange?: (open: boolean) => void;
  onChange: (next: string | null) => void;
}) {
  const items = noneLabel ? [{ value: NONE, label: noneLabel }, ...options] : [...options];

  return (
    <Select.Root
      defaultOpen={defaultOpen}
      value={value ?? (noneLabel ? NONE : "")}
      items={items}
      disabled={disabled}
      onOpenChange={onOpenChange}
      onValueChange={(next) => onChange(next === NONE ? null : String(next))}
    >
      <Select.Trigger id={id} size={size} aria-label={label}>
        <Select.Value placeholder={placeholder} />
      </Select.Trigger>
      <Select.Popup {...popupProps}>
        {items.map((option) => (
          <Select.Item key={option.value} value={option.value} disabled={option.disabled}>
            {option.label}
          </Select.Item>
        ))}
      </Select.Popup>
    </Select.Root>
  );
}
