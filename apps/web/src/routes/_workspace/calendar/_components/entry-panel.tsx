import { useState } from "react";
import {
  DAY_OFF_TYPES,
  type CalendarEntryDto,
  type CalendarEntryType,
} from "@/lib/domain/calendar";
import {
  DatePicker,
  Field,
  Input,
  SegmentedControl,
  Checkbox,
  Textarea,
  TimePicker,
} from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useBusy } from "@/lib/ui/busy";
import { createEntry, updateEntry, type EntryInput } from "../_lib/calendar-api";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { AUDIENCE_LABELS, typeLabels } from "../_lib/presentation";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

const AUDIENCE_OPTIONS = (["everyone", "staff"] as const).map((value) => ({
  value,
  label: AUDIENCE_LABELS[value],
}));

const blank = (day: string): EntryInput => ({
  title: "",
  type: "event",
  startDate: day,
  endDate: day,
  startTime: null,
  endTime: null,
  location: "",
  audience: "everyone",
  description: "",
});

const fromEntry = (entry: CalendarEntryDto): EntryInput => ({
  title: entry.title,
  type: entry.type,
  startDate: entry.startDate,
  endDate: entry.endDate,
  startTime: entry.startTime,
  endTime: entry.endTime,
  location: entry.location,
  audience: entry.audience,
  description: entry.description,
});

/**
 * A school calendar entry in the side panel: a new one starts on the day it was opened from, an
 * existing one opens as it is. Days off last the whole day and are for everyone, so the form drops
 * the times and the audience for them instead of letting the API refuse.
 */
export function EntryPanel({
  entry,
  day,
  onSaved,
  onRemove,
  onClose,
}: {
  /** The entry being changed; left out for a new one. */
  entry?: CalendarEntryDto;
  /** The day a new entry starts on. */
  day: string;
  onSaved: () => void;
  /** Present when the person may remove the entry. */
  onRemove?: () => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const terms = useTerms();
  const labels = typeLabels(terms);
  const typeOptions = (Object.keys(labels) as CalendarEntryType[]).map((value) => ({
    value,
    label: labels[value],
  }));
  const [draft, setDraft] = useState<EntryInput>(() => (entry ? fromEntry(entry) : blank(day)));
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const dayOff = DAY_OFF_TYPES.includes(draft.type);
  const timed = draft.startTime !== null;
  const edit = (change: Partial<EntryInput>) => setDraft((current) => ({ ...current, ...change }));

  async function save() {
    await runBusy(async () => {
      setError(null);
      const input: EntryInput = {
        ...draft,
        title: draft.title.trim(),
        location: draft.location.trim(),
        description: draft.description.trim(),
        ...(dayOff ? { startTime: null, endTime: null, audience: "everyone" as const } : {}),
      };
      try {
        await (entry ? updateEntry(entry.id, input) : createEntry(input));
        onSaved();
        onClose();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That entry could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title={entry ? "Calendar entry" : "New calendar entry"}
      submitLabel={entry ? "Save changes" : "Add to calendar"}
      busy={busy}
      submitDisabled={draft.title.trim() === ""}
      error={error}
      menu={
        entry && onRemove
          ? {
              optionsLabel: "Entry options",
              deleteLabel: "Remove from calendar",
              onDelete: onRemove,
            }
          : undefined
      }
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="entry-title">Title</Field.Label>
          <Input
            id="entry-title"
            value={draft.title}
            onValueChange={(title) => edit({ title })}
            maxLength={80}
            placeholder={terms.eventExample}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="entry-type">Kind of day</Field.Label>
          <OptionSelect
            id="entry-type"
            value={draft.type}
            options={typeOptions}
            onChange={(type) => type && edit({ type: type as CalendarEntryType })}
          />
          {dayOff ? (
            <Field.Description>
              {`The ${lower(terms.institution.one)} is closed: it lasts all day, for everyone.`}
            </Field.Description>
          ) : null}
        </Field.Root>
        <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_2"}>
          <Field.Root>
            <Field.Label htmlFor="entry-start">Starts</Field.Label>
            <DatePicker
              id="entry-start"
              size="sm"
              dateFormat={dateOrder}
              weekStartsOn={1}
              placeholder={datePlaceholder}
              value={draft.startDate}
              onChange={(startDate) =>
                startDate &&
                edit({
                  startDate,
                  endDate: draft.endDate < startDate || timed ? startDate : draft.endDate,
                })
              }
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="entry-end">Ends</Field.Label>
            <DatePicker
              id="entry-end"
              size="sm"
              dateFormat={dateOrder}
              weekStartsOn={1}
              placeholder={datePlaceholder}
              minDate={draft.startDate}
              disabled={timed}
              value={draft.endDate}
              onChange={(endDate) => endDate && edit({ endDate })}
            />
          </Field.Root>
        </div>
        {dayOff ? null : (
          <>
            <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
              <Checkbox
                checked={!timed}
                onCheckedChange={(allDay) =>
                  edit(
                    allDay
                      ? { startTime: null, endTime: null }
                      : { startTime: "09:00", endTime: "10:00", endDate: draft.startDate },
                  )
                }
              >
                All day
              </Checkbox>
            </div>
            {timed ? (
              <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_2"}>
                <Field.Root>
                  <Field.Label htmlFor="entry-from">From</Field.Label>
                  <TimePicker
                    id="entry-from"
                    value={draft.startTime}
                    onChange={(startTime) => startTime && edit({ startTime })}
                  />
                </Field.Root>
                <Field.Root>
                  <Field.Label htmlFor="entry-to">To</Field.Label>
                  <TimePicker
                    id="entry-to"
                    value={draft.endTime}
                    invalid={Boolean(
                      draft.endTime && draft.startTime && draft.endTime <= draft.startTime,
                    )}
                    onChange={(endTime) => endTime && edit({ endTime })}
                  />
                </Field.Root>
              </div>
            ) : null}
            <Field.Root>
              <Field.Label htmlFor="entry-audience">For</Field.Label>
              <SegmentedControl
                aria-label="Who it is for"
                value={draft.audience}
                options={AUDIENCE_OPTIONS}
                onValueChange={(audience) => edit({ audience })}
              />
            </Field.Root>
          </>
        )}
        <Field.Root>
          <Field.Label htmlFor="entry-location">Place</Field.Label>
          <Input
            id="entry-location"
            value={draft.location}
            onValueChange={(location) => edit({ location })}
            maxLength={120}
            placeholder="Main hall, Ground B"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="entry-note">Note</Field.Label>
          <Textarea
            id="entry-note"
            size="sm"
            resize="auto"
            maxRows={5}
            maxLength={400}
            value={draft.description}
            onValueChange={(description) => edit({ description })}
            placeholder="What people should know or bring"
          />
        </Field.Root>
      </div>
    </FormPanel>
  );
}
