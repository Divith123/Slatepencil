import { useState } from "react";

import { Field, Input } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useBusy } from "@/lib/ui/busy";
import { parseMoney } from "@/lib/domain/money";
import { createRoute } from "../../_lib/transport-api";
import { firstStop, StopsEditor, stopsPayload } from "./stops-editor";

/** A new road, added in the side panel. A road that exists opens as `RoutePanel`. */
export function NewRoutePanel({
  vehicles,
  currency,
  onChanged,
  onClose,
}: {
  vehicles: { id: string; name: string }[];
  currency: string;
  onChanged: () => void;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const [code, setCode] = useState("");
  const [vehicleId, setVehicleId] = useState<string | null>(null);
  const [fee, setFee] = useState("");
  const [stops, setStops] = useState(firstStop);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        await createRoute({
          name: name.trim(),
          code: code.trim(),
          vehicleId,
          monthlyFee: parseMoney(fee, currency) ?? 0,
          stops: stopsPayload(stops),
        });
        onChanged();
        onClose();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That route could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title="New route"
      submitLabel="Add route"
      busy={busy}
      submitDisabled={name.trim() === "" || code.trim() === ""}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="route-name">Name</Field.Label>
          <Input
            id="route-name"
            value={name}
            onValueChange={setName}
            maxLength={120}
            placeholder="The name people say"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="route-code">Code</Field.Label>
          <Input
            id="route-code"
            value={code}
            onValueChange={(value) => setCode(value.toUpperCase())}
            maxLength={12}
            placeholder="R1, NORTH, …"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Vehicle</Field.Label>
          <OptionSelect
            label="Vehicle"
            value={vehicleId}
            noneLabel="No vehicle yet"
            options={vehicles.map((one) => ({ value: one.id, label: one.name }))}
            onChange={setVehicleId}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="route-fee">Monthly fee</Field.Label>
          <Input
            id="route-fee"
            inputMode="decimal"
            value={fee}
            onValueChange={setFee}
            placeholder="0"
          />
        </Field.Root>
        <StopsEditor stops={stops} editable onChange={setStops} />
      </div>
    </FormPanel>
  );
}
