import { useState } from "react";

import { Field, Input, Checkbox } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { createVehicle } from "../../_lib/transport-api";

/** A new vehicle, added in the side panel. A vehicle that exists opens as `VehiclePanel`. */
export function NewVehiclePanel({
  attendantRequired,
  onChanged,
  onClose,
}: {
  /** True for an institution that carries children, where an attendant is expected. */
  attendantRequired: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const [plate, setPlate] = useState("");
  const [capacity, setCapacity] = useState("30");
  const [driver, setDriver] = useState("");
  const [phone, setPhone] = useState("");
  const [attendant, setAttendant] = useState("");
  const [accessible, setAccessible] = useState(false);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        await createVehicle({
          name: name.trim(),
          registrationNumber: plate.trim(),
          capacity: Number(capacity) || 30,
          driverName: driver.trim(),
          driverPhone: phone.trim(),
          attendantName: attendant.trim(),
          accessible,
        });
        onChanged();
        onClose();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That vehicle could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title="New vehicle"
      submitLabel="Add vehicle"
      busy={busy}
      submitDisabled={name.trim() === "" || plate.trim() === ""}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="vehicle-name">Name</Field.Label>
          <Input
            id="vehicle-name"
            value={name}
            onValueChange={setName}
            maxLength={80}
            placeholder="Bus 1, Van A, …"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="vehicle-plate">Registration number</Field.Label>
          <Input
            id="vehicle-plate"
            value={plate}
            onValueChange={(value) => setPlate(value.toUpperCase())}
            maxLength={20}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="vehicle-capacity">Seats</Field.Label>
          <Input
            id="vehicle-capacity"
            inputMode="numeric"
            value={capacity}
            onValueChange={setCapacity}
            maxLength={3}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="vehicle-driver">Driver</Field.Label>
          <Input
            id="vehicle-driver"
            value={driver}
            onValueChange={setDriver}
            maxLength={80}
            placeholder="Who drives it"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="vehicle-phone">Driver's phone</Field.Label>
          <Input
            id="vehicle-phone"
            value={phone}
            onValueChange={setPhone}
            maxLength={40}
            placeholder="Optional"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="vehicle-attendant">Attendant</Field.Label>
          <Input
            id="vehicle-attendant"
            value={attendant}
            onValueChange={setAttendant}
            maxLength={80}
            placeholder={
              attendantRequired
                ? "Children ride this bus, so name who looks after them"
                : "Optional"
            }
          />
        </Field.Root>
        <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
          <Checkbox checked={accessible} onCheckedChange={setAccessible}>
            Has a lift or ramp
          </Checkbox>
        </div>
      </div>
    </FormPanel>
  );
}
