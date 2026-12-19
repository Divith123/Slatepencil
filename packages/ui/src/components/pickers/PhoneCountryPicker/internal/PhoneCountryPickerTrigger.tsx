"use client";

import { isNonEmptyString } from "../../../../utilities/guards/guards";
import { useId } from "react";

import { Dropdown } from "../../../navigation/Dropdown/Dropdown";
import { IconChevronDown, IconWorld } from "../../../../icons";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../../utilities/guards/isDefined";

import { phoneCountryPickerRecipe } from "../PhoneCountryPicker.classes";
import { type PhoneCountryPickerTriggerProps } from "../types/PhoneCountryPickerTriggerProps";

const styles = phoneCountryPickerRecipe();

export const PhoneCountryPickerTrigger = ({
  country,
  className,
  "aria-describedby": ariaDescribedBy,
  ...props
}: PhoneCountryPickerTriggerProps) => {
  const selectedCountryLabelId = useId();
  const describedBy =
    [isDefined(country) && selectedCountryLabelId, ariaDescribedBy]
      .filter(isNonEmptyString)
      .join(" ") || undefined;

  return (
    <Dropdown.Trigger
      {...props}
      aria-describedby={describedBy}
      className={mergeClassNames(styles.trigger, className)}
    >
      <span className={styles.triggerFlag} aria-hidden>
        {country?.flag ?? <IconWorld />}
      </span>
      {isDefined(country) && (
        <span id={selectedCountryLabelId} className={styles.selectedCountryLabel}>
          {country.label}
        </span>
      )}
      <IconChevronDown className={styles.chevron} aria-hidden />
    </Dropdown.Trigger>
  );
};
