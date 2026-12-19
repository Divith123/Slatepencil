"use client";

import { useMemo, useState } from "react";
import { addMonths, getMonth, getYear, setMonth, setYear } from "date-fns";

import { IconChevronLeft, IconChevronRight } from "../../../../icons";
import { LightIconButton } from "../../../actions/LightIconButton/LightIconButton";
import { Select } from "../../../selection/Select/Select";
import {
  fromISODate,
  getMonthOptions,
  getYearOptions,
  toISODate,
  type DateFormat,
} from "../../internal/dateTimeFormat";

import { datePickerRecipe } from "../DatePicker.classes";
import { DatePickerInput } from "./DatePickerInput";

const styles = datePickerRecipe();

const YEAR_OPTIONS = getYearOptions();

type DatePickerHeaderProps = {
  /** Month shown by the calendar, as `YYYY-MM-DD`. */
  month: string;
  /** Date in the typed field, as `YYYY-MM-DD`, or null. */
  value: string | null;
  onChange?: (value: string | null) => void;
  /** Called when Enter is pressed in the typed field. */
  onSubmit?: () => void;
  /** Moves the shown month without picking a day. */
  onNavigate: (value: string) => void;
  prevMonthButtonDisabled: boolean;
  nextMonthButtonDisabled: boolean;
  dateFormat: DateFormat;
  locale?: string;
  previousLabel: string;
  nextLabel: string;
};

export const DatePickerHeader = ({
  month,
  value,
  onChange,
  onSubmit,
  onNavigate,
  prevMonthButtonDisabled,
  nextMonthButtonDisabled,
  dateFormat,
  locale,
  previousLabel,
  nextLabel,
}: DatePickerHeaderProps) => {
  const [today] = useState(() => new Date());
  const shown = fromISODate(month) ?? today;
  const monthOptions = useMemo(() => getMonthOptions(locale), [locale]);

  return (
    <>
      {
        <DatePickerInput
          value={value}
          onChange={onChange}
          onSubmit={onSubmit}
          dateFormat={dateFormat}
        />
      }
      <div className={styles.header}>
        <Select.Root
          items={monthOptions}
          value={getMonth(shown) + 1}
          onValueChange={(next) => {
            if (typeof next === "number") onNavigate(toISODate(setMonth(shown, next - 1)));
          }}
        >
          <Select.Trigger aria-label="Month">
            <Select.Value />
          </Select.Trigger>
          <Select.Popup>
            {monthOptions.map((option) => (
              <Select.Item key={option.value} value={option.value}>
                {option.label}
              </Select.Item>
            ))}
          </Select.Popup>
        </Select.Root>
        <Select.Root
          items={YEAR_OPTIONS}
          value={getYear(shown)}
          onValueChange={(next) => {
            if (typeof next === "number") onNavigate(toISODate(setYear(shown, next)));
          }}
        >
          <Select.Trigger aria-label="Year">
            <Select.Value />
          </Select.Trigger>
          <Select.Popup>
            {YEAR_OPTIONS.map((option) => (
              <Select.Item key={option.value} value={option.value}>
                {option.label}
              </Select.Item>
            ))}
          </Select.Popup>
        </Select.Root>
        <LightIconButton
          size="md"
          aria-label={previousLabel}
          disabled={prevMonthButtonDisabled}
          onClick={() => onNavigate(toISODate(addMonths(shown, -1)))}
        >
          <IconChevronLeft />
        </LightIconButton>
        <LightIconButton
          size="md"
          aria-label={nextLabel}
          disabled={nextMonthButtonDisabled}
          onClick={() => onNavigate(toISODate(addMonths(shown, 1)))}
        >
          <IconChevronRight />
        </LightIconButton>
      </div>
    </>
  );
};
