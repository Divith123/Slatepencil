"use client";

import { Dropdown } from "../../../navigation/Dropdown/Dropdown";
import { IconChevronDown } from "../../../../icons";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { currencyPickerRecipe } from "../CurrencyPicker.classes";
import { type CurrencyPickerTriggerProps } from "../types/CurrencyPickerTriggerProps";

const styles = currencyPickerRecipe();

export const CurrencyPickerTrigger = ({
  value,
  className,
  ...props
}: CurrencyPickerTriggerProps) => (
  <Dropdown.Trigger {...props} className={mergeClassNames(styles.trigger, className)}>
    {value}
    <IconChevronDown aria-hidden className={styles.chevron} />
  </Dropdown.Trigger>
);
