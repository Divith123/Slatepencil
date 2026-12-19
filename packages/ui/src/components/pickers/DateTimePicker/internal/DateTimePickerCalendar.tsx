"use client";

import { useState } from "react";
import ReactDatePicker from "react-datepicker";

import { IconCalendarX } from "../../../../icons";
import { Text } from "../../../typography/Text/Text";

import { datePickerRecipe } from "../../DatePicker/DatePicker.classes";
import { DateTimePickerHeader } from "./DateTimePickerHeader";
import { type DateTimePickerCalendarProps } from "../types/DateTimePickerCalendarProps";

const datePickerStyles = datePickerRecipe();

/** An always-open month calendar with a typed date and time field, a time row and a Clear row. */
export const DateTimePickerCalendar = ({
  value,
  onChange,
  onSelect,
  clear = "allowed",
  onClear,
  weekStartsOn = 0,
  dateFormat = "month-first",
  timeFormat = "24h",
  locale,
  timeZoneLabel,
  minDate,
  maxDate,
  clearLabel = "Clear",
  previousLabel = "Previous",
  nextLabel = "Next",
  monthYearLabel = "Select month and year",
}: DateTimePickerCalendarProps) => {
  const [today] = useState(() => new Date());
  const date = value ?? today;

  /** A picked day keeps the time of day already in view. */
  const withTimeOfDay = (picked: Date): Date => {
    const next = new Date(picked);
    next.setHours(date.getHours(), date.getMinutes(), 0, 0);
    return next;
  };

  return (
    <div className={datePickerStyles.container}>
      <div className={clear === "allowed" ? datePickerStyles.clearable : undefined}>
        <ReactDatePicker
          open
          disabledKeyboardNavigation
          selected={value}
          openToDate={date}
          calendarStartDay={weekStartsOn}
          minDate={minDate}
          maxDate={maxDate}
          onChange={(picked: Date | null) => {
            if (picked) onChange?.(withTimeOfDay(picked));
          }}
          onSelect={(picked: Date | null) => {
            if (picked) onSelect?.(withTimeOfDay(picked));
          }}
          renderCustomHeader={({ prevMonthButtonDisabled, nextMonthButtonDisabled }) => (
            <DateTimePickerHeader
              date={date}
              value={value}
              onChange={onChange}
              prevMonthButtonDisabled={prevMonthButtonDisabled}
              nextMonthButtonDisabled={nextMonthButtonDisabled}
              dateFormat={dateFormat}
              timeFormat={timeFormat}
              locale={locale}
              timeZoneLabel={timeZoneLabel}
              previousLabel={previousLabel}
              nextLabel={nextLabel}
              monthYearLabel={monthYearLabel}
            />
          )}
        />
      </div>
      {clear === "allowed" && (
        <button type="button" className={datePickerStyles.clearButton} onClick={() => onClear?.()}>
          <IconCalendarX size={16} aria-hidden />
          <Text>{clearLabel}</Text>
        </button>
      )}
    </div>
  );
};
