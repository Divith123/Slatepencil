"use client";

import { format } from "date-fns";
import { clsx } from "clsx";

import { IconCalendar } from "../../../icons";
import { Input } from "../../inputs/Input/Input";
import { Popover } from "../../overlays/Popover/Popover";
import { fromISODate, getDatePattern } from "../internal/dateTimeFormat";
import { usePickerPopover } from "../internal/usePickerPopover";

import { datePickerRecipe } from "./DatePicker.classes";
import { DatePickerCalendar } from "./internal/DatePickerCalendar";
import { type DatePickerProps } from "./types/DatePickerProps";

const styles = datePickerRecipe();

/** A read-only date field that opens a calendar. Pick a day to set the value. */
export const DatePicker = ({
  value = null,
  onChange,
  disabled = false,
  placeholder = "Select a date",
  size = "md",
  invalid,
  name,
  id,
  "aria-label": ariaLabel,
  inputProps,
  className,
  dateFormat = "month-first",
  clear = "allowed",
  ...calendarProps
}: DatePickerProps) => {
  const { id: inputPropsId, ...restInputProps } = inputProps ?? {};
  const { open, draft, setDraft, handleOpenChange, handleTriggerKeyDown, commit } =
    usePickerPopover(value, disabled, onChange);
  const selected = value ? fromISODate(value) : null;

  return (
    <div className={clsx(styles.root, className)}>
      <div className={styles.field}>
        <Popover.Root open={open} onOpenChange={handleOpenChange}>
          <Popover.Trigger
            nativeButton={false}
            render={
              <Input
                {...restInputProps}
                readOnly
                size={size}
                value={selected ? format(selected, getDatePattern(dateFormat)) : ""}
                placeholder={placeholder}
                disabled={disabled}
                name={name}
                id={id ?? inputPropsId}
                aria-label={ariaLabel}
                aria-invalid={invalid || undefined}
                className={styles.trigger}
                onKeyDown={handleTriggerKeyDown}
              />
            }
          />
          <Popover.Popup
            data-foley-enter="pop"
            side="bottom"
            align="start"
            sideOffset={8}
            className={styles.popup}
          >
            <DatePickerCalendar
              {...calendarProps}
              value={draft}
              dateFormat={dateFormat}
              clear={clear}
              onChange={setDraft}
              onSelect={commit}
              onClear={() => commit(null)}
            />
          </Popover.Popup>
        </Popover.Root>
        <span className={styles.leadIcon} aria-hidden>
          <IconCalendar size={16} />
        </span>
      </div>
    </div>
  );
};
