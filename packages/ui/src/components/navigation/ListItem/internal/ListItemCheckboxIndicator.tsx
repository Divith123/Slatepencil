"use client";

import { clsx } from "clsx";

import { CheckboxCheckMark } from "../../../selection/Checkbox/internal/CheckboxMarks";
import { checkboxRecipe } from "../../../selection/Checkbox/Checkbox.classes";

const checkboxStyles = checkboxRecipe();

type ListItemCheckboxIndicatorProps = {
  checked: boolean;
  disabled: boolean;
};

export const ListItemCheckboxIndicator = ({
  checked,
  disabled,
}: ListItemCheckboxIndicatorProps) => (
  <span
    aria-hidden
    className={clsx(
      checkboxStyles.root,
      checkboxStyles.solid,
      checkboxStyles.sm,
      checkboxStyles.square,
      checkboxStyles.accent,
    )}
    data-checked={checked || undefined}
    data-disabled={disabled || undefined}
  >
    <span className={checkboxStyles.box}>
      {checked && (
        <span className={checkboxStyles.indicator}>
          <CheckboxCheckMark />
        </span>
      )}
    </span>
  </span>
);
