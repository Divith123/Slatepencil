"use client";

import { format } from "date-fns";
import { clsx } from "clsx";

import { IconCalendar } from "../../../icons";
import { Input } from "../../inputs/Input/Input";
import { Popover } from "../../overlays/Popover/Popover";
import { datePickerRecipe } from "../DatePicker/DatePicker.classes";
import { getDateTimePattern } from "../internal/dateTimeFormat";
import { usePickerPopover } from "../internal/usePickerPopover";

import { DateTimePickerCalendar } from "./internal/DateTimePickerCalendar";
import { type DateTimePickerProps } from "./types/DateTimePickerProps";

const datePickerStyles = datePickerRecipe();

/** A read-only date and time field that opens a calendar with a time row. */
export const DateTimePicker = ({
  value = null,
  onChange,
  disabled = false,
  placeholder = "Select a date and time",
  size = "md",
  invalid,
  name,
  id,
  "aria-label": ariaLabel,
  inputProps,
  className,
  dateFormat = "month-first",
  timeFormat = "24h",
  clear = "allowed",
  ...calendarProps
}: DateTimePickerProps) => {
  const { id: inputPropsId, ...restInputProps } = inputProps ?? {};
  const { open, draft, setDraft, handleOpenChange, handleTriggerKeyDown, commit } =
    usePickerPopover(value, disabled, onChange);

  return (
    <div className={clsx(datePickerStyles.root, className)}>
      <div className={datePickerStyles.field}>
        <Popover.Root open={open} onOpenChange={handleOpenChange}>
          <Popover.Trigger
            nativeButton={false}
            render={
              <Input
                {...restInputProps}
                readOnly
                size={size}
                value={value ? format(value, getDateTimePattern(dateFormat, timeFormat)) : ""}
                placeholder={placeholder}
                disabled={disabled}
                name={name}
                id={id ?? inputPropsId}
                aria-label={ariaLabel}
                aria-invalid={invalid || undefined}
                className={datePickerStyles.trigger}
                onKeyDown={handleTriggerKeyDown}
              />
            }
          />
          <Popover.Popup
            data-foley-enter="pop"
            side="bottom"
            align="start"
            sideOffset={8}
            className={datePickerStyles.popup}
          >
            <DateTimePickerCalendar
              {...calendarProps}
              value={draft}
              dateFormat={dateFormat}
              timeFormat={timeFormat}
              clear={clear}
              onChange={setDraft}
              onSelect={commit}
              onClear={() => commit(null)}
            />
          </Popover.Popup>
        </Popover.Root>
        <span className={datePickerStyles.leadIcon} aria-hidden>
          <IconCalendar size={16} />
        </span>
      </div>
    </div>
  );
};
