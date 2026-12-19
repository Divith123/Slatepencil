"use client";

import { useRender } from "@base-ui/react/use-render";
import { isNonEmptyArray } from "../../../../utilities/guards/guards";
import { clsx } from "clsx";
import { useState } from "react";

import { Dropdown } from "../../../navigation/Dropdown/Dropdown";
import { OverflowingTextWithTooltip } from "../../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";
import { isDefined } from "../../../../utilities/guards/isDefined";

import { currencyPickerRecipe } from "../CurrencyPicker.classes";
import { getCurrencyPickerLabel } from "./getCurrencyPickerLabel";
import { type CurrencyPickerOptionsProps } from "../types/CurrencyPickerOptionsProps";

const styles = currencyPickerRecipe();

export const CurrencyPickerOptions = ({
  currencies,
  value,
  onValueChange,
  disabled = false,
  searchLabel = "Search",
  emptyLabel = "No results",
  className,
  render,
  ref,
  ...props
}: CurrencyPickerOptionsProps) => {
  const [search, setSearch] = useState("");
  const normalizedSearch = search.trim().toLowerCase();
  const matchingCurrencies = currencies.filter((currency) =>
    getCurrencyPickerLabel(currency).toLowerCase().includes(normalizedSearch),
  );
  const hasMatchingCurrencies = isNonEmptyArray(matchingCurrencies);
  const selectedCurrency = matchingCurrencies.find(({ code }) => code === value);
  const orderedCurrencies = isDefined(selectedCurrency)
    ? [selectedCurrency, ...matchingCurrencies.filter(({ code }) => code !== value)]
    : matchingCurrencies;

  return useRender({
    render,
    ref,
    props: {
      ...props,
      className: clsx(styles.options, className),
      children: (
        <>
          <Dropdown.Search
            value={search}
            placeholder={searchLabel}
            aria-label={searchLabel}
            onValueChange={setSearch}
            disabled={disabled}
          />
          <Dropdown.Separator />
          {hasMatchingCurrencies && (
            <Dropdown.Section overflow="scroll">
              {orderedCurrencies.map((currency) => (
                <Dropdown.OptionItem
                  key={currency.code}
                  selected={currency.code === value}
                  disabled={disabled || currency.disabled}
                  onSelect={() => onValueChange(currency.code)}
                >
                  <OverflowingTextWithTooltip text={getCurrencyPickerLabel(currency)} />
                </Dropdown.OptionItem>
              ))}
            </Dropdown.Section>
          )}
          <Dropdown.Empty className={styles.emptyStatus}>
            {hasMatchingCurrencies ? null : emptyLabel}
          </Dropdown.Empty>
        </>
      ),
    },
  });
};
