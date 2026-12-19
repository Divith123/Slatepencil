import { useState } from "react";

import { Field, Input } from "@repo/ui";

import { HOSTEL_LIMITS } from "@/lib/domain/hostel";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { createBuilding } from "../../_lib/hostel-api";

/** A new building, added in the side panel; its rooms and beds are added once it exists. */
export function NewBuildingPanel({
  onCreated,
  onClose,
}: {
  onCreated: (id: string) => void;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const [code, setCode] = useState("");
  const [warden, setWarden] = useState("");
  const [phone, setPhone] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        const made = await createBuilding({
          name: name.trim(),
          code: code.trim(),
          wardenName: warden.trim(),
          wardenPhone: phone.trim(),
        });
        onCreated(made.id);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That building could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title="New building"
      submitLabel="Add building"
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
          <Field.Label htmlFor="building-name">Name</Field.Label>
          <Input
            id="building-name"
            value={name}
            onValueChange={setName}
            maxLength={HOSTEL_LIMITS.nameMax}
            placeholder="The name people say"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="building-code">Code</Field.Label>
          <Input
            id="building-code"
            value={code}
            onValueChange={(value) => setCode(value.toUpperCase())}
            maxLength={HOSTEL_LIMITS.codeMax}
            placeholder="A, NORTH, …"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="building-warden">Warden</Field.Label>
          <Input
            id="building-warden"
            value={warden}
            onValueChange={setWarden}
            maxLength={HOSTEL_LIMITS.nameMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="building-phone">Warden's phone</Field.Label>
          <Input
            id="building-phone"
            inputMode="tel"
            value={phone}
            onValueChange={setPhone}
            maxLength={HOSTEL_LIMITS.phoneMax}
          />
        </Field.Root>
      </div>
    </FormPanel>
  );
}
