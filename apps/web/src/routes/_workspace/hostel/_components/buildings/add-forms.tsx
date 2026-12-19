import { useState } from "react";

import { Button, Input } from "@repo/ui";

import { HOSTEL_LIMITS } from "@/lib/domain/hostel";

/** A single line that adds one thing by name: a bed to a room. */
export function AddBedForm({
  roomLabel,
  disabled,
  onAdd,
}: {
  roomLabel: string;
  disabled: boolean;
  /** Resolves true when the bed was added, so the field is cleared only then. */
  onAdd: (label: string) => Promise<boolean>;
}) {
  const [label, setLabel] = useState("");

  return (
    <form
      className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
      onSubmit={(event) => {
        event.preventDefault();
        const next = label.trim();
        if (next === "") return;
        void onAdd(next).then((added) => added && setLabel(""));
      }}
    >
      <Input
        aria-label={`New bed in room ${roomLabel}`}
        placeholder="New bed"
        size="sm"
        value={label}
        maxLength={HOSTEL_LIMITS.labelMax}
        onValueChange={setLabel}
      />
      <Button type="submit" size="sm" disabled={disabled || label.trim() === ""}>
        Add bed
      </Button>
    </form>
  );
}

/** The room that is being added: its number, its floor and how many beds to make in it. */
export function AddRoomForm({
  disabled,
  onAdd,
}: {
  disabled: boolean;
  onAdd: (room: { label: string; floor: number; beds: number }) => Promise<boolean>;
}) {
  const [label, setLabel] = useState("");
  const [floor, setFloor] = useState("0");
  const [beds, setBeds] = useState("2");
  const floorNumber = Number.parseInt(floor, 10);
  const bedCount = Number.parseInt(beds, 10);
  const valid =
    label.trim() !== "" &&
    Number.isInteger(floorNumber) &&
    floorNumber >= HOSTEL_LIMITS.floorMin &&
    floorNumber <= HOSTEL_LIMITS.floorMax &&
    Number.isInteger(bedCount) &&
    bedCount >= 0 &&
    bedCount <= HOSTEL_LIMITS.bedsPerRoomMax;

  return (
    <form
      aria-label="Add a room"
      className={
        "slatepencil-d_grid slatepencil-grid-tc_repeat(3,_minmax(0,_1fr)) slatepencil-ai_end slatepencil-gap_2"
      }
      onSubmit={(event) => {
        event.preventDefault();
        if (!valid) return;
        void onAdd({ label: label.trim(), floor: floorNumber, beds: bedCount }).then((added) => {
          if (added) setLabel("");
        });
      }}
    >
      <Input
        aria-label="Room number or name"
        placeholder="Room"
        size="sm"
        value={label}
        maxLength={HOSTEL_LIMITS.labelMax}
        onValueChange={setLabel}
      />
      <Input
        aria-label="Floor"
        placeholder="Floor"
        size="sm"
        inputMode="numeric"
        value={floor}
        onValueChange={setFloor}
      />
      <Input
        aria-label="Beds to make"
        placeholder="Beds"
        size="sm"
        inputMode="numeric"
        value={beds}
        onValueChange={setBeds}
      />
      <div className={"slatepencil-grid-c_1_/_-1"}>
        <Button type="submit" size="sm" disabled={disabled || !valid}>
          Add room
        </Button>
      </div>
    </form>
  );
}
