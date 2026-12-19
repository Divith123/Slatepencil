import { useState } from "react";

import { Checkbox, TimePicker, Text } from "@repo/ui";

import type { StaffDayMark } from "@/lib/domain/payroll";

import { WEEKDAY_NAMES, WEEKDAY_OPTIONS } from "../../_lib/types";
import { FormPanel } from "@/routes/_components/forms/frames/form-panel";

interface DayForm {
  weekday: number;
  start: string;
  end: string;
  on: boolean;
}

/** Edits one person's week: each day on or off, with the hours it keeps. */
export function WeeklyShiftsPanel({
  person,
  days,
  busy,
  onSave,
  onClose,
}: {
  person: StaffDayMark;
  days: { weekday: number; start: string; end: string }[];
  busy: boolean;
  onSave: (staffId: string, days: { weekday: number; start: string; end: string }[]) => void;
  onClose: () => void;
}) {
  const [form, setForm] = useState<DayForm[]>(
    WEEKDAY_OPTIONS.map((option) => {
      const found = days.find((day) => day.weekday === Number(option.value));
      return {
        weekday: Number(option.value),
        start: found?.start ?? "09:00",
        end: found?.end ?? "17:00",
        on: found !== undefined,
      };
    }),
  );
  const [error, setError] = useState<string | null>(null);

  function save() {
    const clash = form.filter(
      (one) => one.on && (!/^\d{2}:\d{2}$/.test(one.start) || !/^\d{2}:\d{2}$/.test(one.end)),
    );
    if (clash.length > 0) {
      setError("Write each hour as HH:MM, in 24 hours.");
      return;
    }
    const backwards = form.filter((one) => one.on && one.start >= one.end);
    if (backwards.length > 0) {
      setError("A day cannot end before it starts.");
      return;
    }
    onSave(
      person.staffId,
      form
        .filter((one) => one.on)
        .map((one) => ({ weekday: one.weekday, start: one.start, end: one.end })),
    );
  }

  return (
    <FormPanel
      title={`${person.staffName}'s week`}
      submitLabel="Save"
      busy={busy}
      error={error}
      onSubmit={save}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_6 slatepencil-p_3"}
      >
        {form.map((one, index) => (
          <div
            key={one.weekday}
            className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
          >
            <Checkbox
              checked={one.on}
              disabled={busy}
              onCheckedChange={(on) =>
                setForm((rows) => rows.map((row, at) => (at === index ? { ...row, on } : row)))
              }
            >
              {WEEKDAY_NAMES[one.weekday]}
            </Checkbox>
            {one.on ? (
              <div
                className={
                  "slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3 smDown:slatepencil-grid-tc_1fr"
                }
              >
                <TimePicker
                  aria-label={`Start on ${WEEKDAY_NAMES[one.weekday]}`}
                  disabled={busy}
                  value={one.start}
                  onChange={(start) =>
                    setForm((rows) =>
                      rows.map((row, at) => (at === index ? { ...row, start: start ?? "" } : row)),
                    )
                  }
                />
                <TimePicker
                  aria-label={`End on ${WEEKDAY_NAMES[one.weekday]}`}
                  disabled={busy}
                  value={one.end}
                  onChange={(end) =>
                    setForm((rows) =>
                      rows.map((row, at) => (at === index ? { ...row, end: end ?? "" } : row)),
                    )
                  }
                />
              </div>
            ) : (
              <Text color="tertiary">Rest day</Text>
            )}
          </div>
        ))}
      </div>
    </FormPanel>
  );
}
