"use client";

import { useState } from "react";
import ReactDatePicker from "react-datepicker";

import { IconCalendarX } from "../../../../icons";
import { Text } from "../../../typography/Text/Text";
import { fromISODate, toISODate } from "../../internal/dateTimeFormat";

import { datePickerRecipe } from "../DatePicker.classes";
import { DatePickerHeader } from "./DatePickerHeader";
import { type DatePickerCalendarProps } from "../types/DatePickerCalendarProps";

const styles = datePickerRecipe();

/** An always-open month calendar with a typed date field, month and year selects and a Clear row. */
export const DatePickerCalendar = ({
  value,
  onChange,
  onSelect,
  clear = "allowed",
  onClear,
  weekStartsOn = 0,
  dateFormat = "month-first",
  locale,
  minDate,
  maxDate,
  disabledDates,
  clearLabel = "Clear",
  previousLabel = "Previous",
  nextLabel = "Next",
}: DatePickerCalendarProps) => {
  const [today] = useState(() => new Date());
  const date = (value ? fromISODate(value) : null) ?? today;
  const resolved = toISODate(date);

  return (
    <div className={styles.container}>
      <div className={clear === "allowed" ? styles.clearable : undefined}>
        <ReactDatePicker
          open
          disabledKeyboardNavigation
          selected={value ? date : null}
          openToDate={date}
          calendarStartDay={weekStartsOn}
          minDate={minDate ? (fromISODate(minDate) ?? undefined) : undefined}
          maxDate={maxDate ? (fromISODate(maxDate) ?? undefined) : undefined}
          excludeDates={disabledDates?.flatMap((day) => fromISODate(day) ?? [])}
          onChange={(picked: Date | null) => {
            if (picked) onChange?.(toISODate(picked));
          }}
          onSelect={(picked: Date | null) => {
            if (picked) onSelect?.(toISODate(picked));
          }}
          renderCustomHeader={({ prevMonthButtonDisabled, nextMonthButtonDisabled }) => (
            <DatePickerHeader
              month={resolved}
              value={value}
              onChange={onChange}
              onSubmit={() => value && onSelect?.(value)}
              onNavigate={(next) => onChange?.(next)}
              prevMonthButtonDisabled={prevMonthButtonDisabled}
              nextMonthButtonDisabled={nextMonthButtonDisabled}
              dateFormat={dateFormat}
              locale={locale}
              previousLabel={previousLabel}
              nextLabel={nextLabel}
            />
          )}
        />
      </div>
      {clear === "allowed" && (
        <button type="button" className={styles.clearButton} onClick={() => onClear?.()}>
          <IconCalendarX size={16} aria-hidden />
          <Text>{clearLabel}</Text>
        </button>
      )}
    </div>
  );
};
