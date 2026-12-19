"use client";

import { clsx } from "clsx";
import { useState } from "react";

import { IconChevronDown } from "../../../icons";
import { isDefined } from "../../../utilities/guards/isDefined";
import { inputRecipe } from "../../inputs/Input/Input.classes";
import { Dropdown } from "../../navigation/Dropdown/Dropdown";
import { selectRecipe } from "../Select/Select.classes";

import { type SearchableSelectProps } from "./types/SearchableSelectProps";
import { filterSearchableSelectOptions } from "./internal/filterSearchableSelectOptions";

const selectStyles = selectRecipe();

const inputStyles = inputRecipe();

export const SearchableSelect = ({
  options,
  value,
  onValueChange,
  placeholder = "Select",
  searchPlaceholder = "Search",
  emptyLabel = "No matches",
  selectedLabel,
  onSearchChange,
  size = "md",
  disabled = false,
  className,
  ...props
}: SearchableSelectProps) => {
  const [search, setSearch] = useState("");
  const visibleOptions = isDefined(onSearchChange)
    ? options
    : filterSearchableSelectOptions(options, search);
  const chosenLabel =
    options.find((option) => option.value === value)?.label ??
    selectedLabel ??
    (value === "" ? undefined : value);

  const changeSearch = (next: string) => {
    setSearch(next);
    onSearchChange?.(next);
  };

  return (
    <Dropdown.Root
      type="picker"
      onOpenChange={(open) => {
        if (open) {
          changeSearch("");
        }
      }}
    >
      <Dropdown.Trigger
        {...props}
        disabled={disabled}
        className={clsx(inputStyles.input, inputStyles[size], selectStyles.trigger, className)}
        data-placeholder={chosenLabel === undefined || undefined}
        data-disabled={disabled || undefined}
      >
        <span className={selectStyles.value}>{chosenLabel ?? placeholder}</span>
        <span className={selectStyles.icon}>
          <IconChevronDown aria-hidden />
        </span>
      </Dropdown.Trigger>
      <Dropdown.Content width="var(--anchor-width)">
        <Dropdown.Search
          value={search}
          placeholder={searchPlaceholder}
          aria-label={searchPlaceholder}
          onValueChange={changeSearch}
        />
        <Dropdown.Separator />
        {visibleOptions.length > 0 ? (
          <Dropdown.Section overflow="scroll">
            {visibleOptions.map((option) => (
              <Dropdown.OptionItem
                key={option.value}
                selected={option.value === value}
                onSelect={() => onValueChange(option.value)}
              >
                {option.label}
              </Dropdown.OptionItem>
            ))}
          </Dropdown.Section>
        ) : (
          <Dropdown.Empty>{emptyLabel}</Dropdown.Empty>
        )}
      </Dropdown.Content>
    </Dropdown.Root>
  );
};
