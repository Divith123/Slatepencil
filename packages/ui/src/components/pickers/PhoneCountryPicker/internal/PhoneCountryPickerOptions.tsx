"use client";

import { isNonEmptyArray } from "../../../../utilities/guards/guards";
import { useState } from "react";

import { Dropdown } from "../../../navigation/Dropdown/Dropdown";
import { OverflowingTextWithTooltip } from "../../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";
import { normalizeSearchText } from "../../../../utilities/strings/normalizeSearchText";
import { isDefined } from "../../../../utilities/guards/isDefined";

import { phoneCountryPickerRecipe } from "../PhoneCountryPicker.classes";
import { type PhoneCountryPickerOptionsProps } from "../types/PhoneCountryPickerOptionsProps";
import { getPhoneCountryOptionLabel } from "./getPhoneCountryOptionLabel";

const styles = phoneCountryPickerRecipe();

export const PhoneCountryPickerOptions = ({
  countries,
  value,
  onValueChange,
  searchLabel = "Search",
  emptyLabel = "No results",
}: PhoneCountryPickerOptionsProps) => {
  const [search, setSearch] = useState("");
  const normalizedSearch = normalizeSearchText(search);
  const matchingCountries = countries.filter(({ label }) =>
    normalizeSearchText(label).includes(normalizedSearch),
  );
  const selectedCountry = matchingCountries.find((country) => country.value === value);
  const orderedCountries = isDefined(selectedCountry)
    ? [selectedCountry, ...matchingCountries.filter((country) => country.value !== value)]
    : matchingCountries;

  return (
    <>
      <Dropdown.Search
        value={search}
        onValueChange={setSearch}
        placeholder={searchLabel}
        aria-label={searchLabel}
      />
      <Dropdown.Separator />
      <Dropdown.Section overflow="scroll">
        {!isNonEmptyArray(orderedCountries) && <Dropdown.Empty>{emptyLabel}</Dropdown.Empty>}
        {orderedCountries.map((country) => {
          const optionLabel = getPhoneCountryOptionLabel(country);

          return (
            <Dropdown.OptionItem
              key={country.value}
              aria-label={optionLabel}
              selected={country.value === value}
              onSelect={() => onValueChange(country.value)}
              startIcon={
                <span className={styles.optionFlag} aria-hidden>
                  {country.flag}
                </span>
              }
            >
              <OverflowingTextWithTooltip
                text={
                  <>
                    {country.label} (<bdi dir="ltr">+{country.callingCode}</bdi>)
                  </>
                }
                tooltipContent={optionLabel}
              />
            </Dropdown.OptionItem>
          );
        })}
      </Dropdown.Section>
    </>
  );
};
