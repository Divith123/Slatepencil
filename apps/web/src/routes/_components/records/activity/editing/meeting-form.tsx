import { useState } from "react";

import { Checkbox, DatePicker, Input, Textarea, TimePicker } from "@repo/ui";

import type { Meeting, MeetingInput } from "../data/activity-api";
import { InlineForm } from "./inline-form";
import { useSave } from "./use-save";
import { useDateOrder } from "@/lib/time/date-format-context";

/** Someone who may be invited: a name and how they are connected to the record. */
export interface Invitee {
  name: string;
  role: string;
}

export const personKey = (person: Invitee) => `${person.name}|${person.role}`;

export function MeetingForm({
  initial,
  people,
  onSave,
  onCancel,
}: {
  initial?: Meeting;
  people: Invitee[];
  onSave: (input: MeetingInput) => Promise<void>;
  onCancel: () => void;
}) {
  const dateOrder = useDateOrder();
  const known = new Set(people.map(personKey));
  const [title, setTitle] = useState(initial?.title ?? "");
  const [heldOn, setHeldOn] = useState<string | null>(initial?.heldOn ?? null);
  const [startTime, setStartTime] = useState<string | null>(initial?.startTime ?? null);
  const [endTime, setEndTime] = useState<string | null>(initial?.endTime ?? null);
  const [location, setLocation] = useState(initial?.location ?? "");
  const [notes, setNotes] = useState(initial?.notes ?? "");
  const [chosen, setChosen] = useState<string[]>(
    (initial?.attendees ?? []).filter((person) => known.has(personKey(person))).map(personKey),
  );
  const [others, setOthers] = useState(
    (initial?.attendees ?? [])
      .filter((person) => !known.has(personKey(person)))
      .map((person) => person.name)
      .join(", "),
  );
  const save = useSave();
  const ready = title.trim() !== "" && heldOn !== null && startTime !== null && endTime !== null;

  function attendees(): Invitee[] {
    const invited = people.filter((person) => chosen.includes(personKey(person)));
    const extra = others
      .split(",")
      .map((name) => name.trim())
      .filter(Boolean)
      .map((name) => ({ name, role: "" }));
    return [...invited, ...extra];
  }

  return (
    <InlineForm
      label={initial ? "Edit meeting" : "Schedule a meeting"}
      submitLabel={initial ? "Save" : "Schedule"}
      busy={save.busy}
      submitDisabled={!ready}
      error={save.error}
      onCancel={onCancel}
      onSubmit={() =>
        void save.run(() =>
          onSave({
            title,
            heldOn: heldOn ?? "",
            startTime: startTime ?? "",
            endTime: endTime ?? "",
            location,
            notes,
            attendees: attendees(),
          }),
        )
      }
    >
      <Input
        size="sm"
        autoComplete="off"
        aria-label="Meeting title"
        placeholder="What is it about"
        value={title}
        onValueChange={(next) => {
          setTitle(next);
          save.clear();
        }}
      />
      <DatePicker
        size="sm"
        dateFormat={dateOrder}
        aria-label="Day of the meeting"
        placeholder="Day"
        value={heldOn}
        onChange={(next) => {
          setHeldOn(next);
          save.clear();
        }}
      />
      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) slatepencil-gap_2"
        }
      >
        <TimePicker
          aria-label="Starts at"
          placeholder="Starts"
          value={startTime}
          onChange={setStartTime}
        />
        <TimePicker aria-label="Ends at" placeholder="Ends" value={endTime} onChange={setEndTime} />
      </div>
      <Input
        size="sm"
        autoComplete="off"
        aria-label="Where"
        placeholder="Where (optional)"
        value={location}
        onValueChange={setLocation}
      />
      {people.length > 0 ? (
        <Checkbox.Group
          aria-label="Who is invited"
          options={people.map((person) => ({
            value: personKey(person),
            label: person.role ? `${person.name} (${person.role})` : person.name,
          }))}
          value={chosen}
          onValueChange={setChosen}
        />
      ) : null}
      <Input
        size="sm"
        autoComplete="off"
        aria-label="Others invited"
        placeholder="Others invited, separated by commas"
        value={others}
        onValueChange={setOthers}
      />
      <Textarea
        size="sm"
        resize="auto"
        maxRows={8}
        aria-label="Agenda or minutes"
        placeholder="Agenda before, minutes after"
        value={notes}
        onValueChange={setNotes}
      />
    </InlineForm>
  );
}
