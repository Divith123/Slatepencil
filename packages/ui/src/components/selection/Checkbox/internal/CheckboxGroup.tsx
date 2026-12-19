"use client";

import { clsx } from "clsx";
import type { ReactNode } from "react";

import { Checkbox } from "../Checkbox";
import { checkboxGroupRecipe } from "./CheckboxGroup.classes";

const styles = checkboxGroupRecipe();

export type CheckboxGroupOption = {
  label: ReactNode;
  value: string;
  disabled?: boolean;
};

export type CheckboxGroupProps = {
  options: readonly CheckboxGroupOption[];
  value?: readonly string[];
  onValueChange?: (value: string[]) => void;
  disabled?: boolean;
  name?: string;
  "aria-label"?: string;
  className?: string;
};

export const CheckboxGroup = ({
  options,
  value,
  onValueChange,
  disabled = false,
  name,
  "aria-label": ariaLabel,
  className,
}: CheckboxGroupProps) => {
  const selected = value ?? [];

  function toggle(optionValue: string, checked: boolean): void {
    const next = checked
      ? [...selected, optionValue]
      : selected.filter((item) => item !== optionValue);
    onValueChange?.(next);
  }

  return (
    <div className={clsx(styles.group, className)} role="group" aria-label={ariaLabel}>
      {options.map((option) => (
        <Checkbox
          key={option.value}
          name={name}
          value={option.value}
          checked={selected.includes(option.value)}
          disabled={disabled || option.disabled}
          onCheckedChange={(checked) => toggle(option.value, checked)}
        >
          {option.label}
        </Checkbox>
      ))}
    </div>
  );
};
