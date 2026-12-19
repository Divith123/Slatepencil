"use client";

import { useMemo } from "react";
import { addMonths, getMonth, getYear, setMonth, setYear } from "date-fns";

import { IconCalendar, IconChevronLeft, IconChevronRight } from "../../../../icons";
import { LightIconButton } from "../../../actions/LightIconButton/LightIconButton";
import { Popover } from "../../../overlays/Popover/Popover";
import { Select } from "../../../selection/Select/Select";
import {
  getMonthOptions,
  getYearOptions,
  toTimeValue,
  type DateFormat,
  type TimeFormat,
} from "../../internal/dateTimeFormat";
import { TimeInput } from "../../TimePicker/internal/TimeInput";

import { dateTimePickerRecipe } from "../DateTimePicker.classes";
import { DateTimePickerInput } from "./DateTimePickerInput";

const styles = dateTimePickerRecipe();

const YEAR_OPTIONS = getYearOptions();

type DateTimePickerHeaderProps = {
  /** The date and time in view; never null (the calendar falls back to now). */
  date: Date;
  /** The value in the typed field, which may be null. */
  value: Date | null;
  onChange?: (value: Date | null) => void;
  prevMonthButtonDisabled: boolean;
  nextMonthButtonDisabled: boolean;
  dateFormat: DateFormat;
  timeFormat: TimeFormat;
  locale?: string;
  timeZoneLabel?: string;
  previousLabel: string;
  nextLabel: string;
  monthYearLabel: string;
};

export const DateTimePickerHeader = ({
  date,
  value,
  onChange,
  prevMonthButtonDisabled,
  nextMonthButtonDisabled,
  dateFormat,
  timeFormat,
  locale,
  timeZoneLabel,
  previousLabel,
  nextLabel,
  monthYearLabel,
}: DateTimePickerHeaderProps) => {
  const monthOptions = useMemo(() => getMonthOptions(locale), [locale]);

  return (
    <>
      {
        <>
          <DateTimePickerInput
            value={value}
            onChange={onChange}
            dateFormat={dateFormat}
            timeFormat={timeFormat}
            timeZoneLabel={timeZoneLabel}
          />
          <div className={styles.separator} />
        </>
      }
      <div className={styles.timeRow}>
        <div className={styles.timeInput}>
          <TimeInput
            value={toTimeValue({ hour: date.getHours(), minute: date.getMinutes() })}
            timeFormat={timeFormat}
            aria-label="Time"
            onChange={(time) => {
              const [hour, minute] = (time ?? "").split(":").map(Number);
              if (hour === undefined || minute === undefined) return;
              const next = new Date(date);
              next.setHours(hour, minute, 0, 0);
              onChange?.(next);
            }}
          />
        </div>
        <div className={styles.rightControls}>
          <Popover.Root>
            <Popover.Trigger
              nativeButton
              render={
                <LightIconButton size="md" aria-label={monthYearLabel}>
                  <IconCalendar />
                </LightIconButton>
              }
            />
            <Popover.Popup side="bottom" align="start" sideOffset={8} className={styles.panel}>
              <div className={styles.monthYear}>
                <Select.Root
                  items={monthOptions}
                  value={getMonth(date) + 1}
                  onValueChange={(next) => {
                    if (typeof next === "number") onChange?.(setMonth(date, next - 1));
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
                  value={getYear(date)}
                  onValueChange={(next) => {
                    if (typeof next === "number") onChange?.(setYear(date, next));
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
              </div>
            </Popover.Popup>
          </Popover.Root>
          <div className={styles.navigation}>
            <LightIconButton
              size="md"
              aria-label={previousLabel}
              disabled={prevMonthButtonDisabled}
              onClick={() => onChange?.(addMonths(date, -1))}
            >
              <IconChevronLeft />
            </LightIconButton>
            <LightIconButton
              size="md"
              aria-label={nextLabel}
              disabled={nextMonthButtonDisabled}
              onClick={() => onChange?.(addMonths(date, 1))}
            >
              <IconChevronRight />
            </LightIconButton>
          </div>
        </div>
      </div>
    </>
  );
};
