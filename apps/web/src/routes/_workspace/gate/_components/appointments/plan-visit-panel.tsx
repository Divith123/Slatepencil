import { useState } from "react";

import { DatePicker, Field, Input, TimePicker } from "@repo/ui";

import { GATE_LIMITS, type IssuedPassDto } from "@/lib/domain/gate";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useDateOrder } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { planVisit } from "../../_lib/gate-api";

/**
 * Planning a visit, which gives the visitor a pass. The panel hands the pass to its caller, which
 * shows it once: it is not kept anywhere that can show it again.
 */
export function PlanVisitPanel({
  day,
  onIssued,
  onClose,
}: {
  day: string;
  onIssued: (issued: IssuedPassDto) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const [name, setName] = useState("");
  const [phone, setPhone] = useState("");
  const [organisation, setOrganisation] = useState("");
  const [purpose, setPurpose] = useState("");
  const [host, setHost] = useState("");
  const [expectedOn, setExpectedOn] = useState<string | null>(day || null);
  const [from, setFrom] = useState<string | null>(null);
  const [until, setUntil] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const timesBackwards = from !== null && until !== null && until <= from;

  async function save() {
    if (!expectedOn) return;
    await runBusy(async () => {
      setError(null);
      try {
        const issued = await planVisit({
          visitorName: name.trim(),
          visitorPhone: phone.trim() || undefined,
          organisation: organisation.trim() || undefined,
          purpose: purpose.trim(),
          hostName: host.trim() || undefined,
          expectedOn,
          expectedFrom: from ?? undefined,
          expectedUntil: until ?? undefined,
        });
        onIssued(issued);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That visit could not be planned.");
      }
    });
  }

  return (
    <FormPanel
      title="Plan a visit"
      submitLabel="Plan and make a pass"
      busy={busy}
      submitDisabled={name.trim() === "" || purpose.trim() === "" || !expectedOn || timesBackwards}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="plan-name">Visitor's name</Field.Label>
          <Input
            id="plan-name"
            value={name}
            onValueChange={setName}
            maxLength={GATE_LIMITS.nameMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="plan-purpose">What it is for</Field.Label>
          <Input
            id="plan-purpose"
            value={purpose}
            onValueChange={setPurpose}
            maxLength={GATE_LIMITS.purposeMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="plan-host">Whom they are seeing (optional)</Field.Label>
          <Input
            id="plan-host"
            value={host}
            onValueChange={setHost}
            maxLength={GATE_LIMITS.hostMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Day</Field.Label>
          <DatePicker
            aria-label="Day of the visit"
            value={expectedOn}
            minDate={day || undefined}
            dateFormat={dateOrder}
            clear="none"
            onChange={setExpectedOn}
          />
        </Field.Root>
        <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
          <Field.Root>
            <Field.Label>From (optional)</Field.Label>
            <TimePicker aria-label="Expected from" value={from} onChange={setFrom} />
          </Field.Root>
          <Field.Root>
            <Field.Label>Until (optional)</Field.Label>
            <TimePicker
              aria-label="Expected until"
              value={until}
              invalid={timesBackwards}
              onChange={setUntil}
            />
          </Field.Root>
        </div>
        <Field.Root>
          <Field.Label htmlFor="plan-organisation">Organisation (optional)</Field.Label>
          <Input
            id="plan-organisation"
            value={organisation}
            onValueChange={setOrganisation}
            maxLength={GATE_LIMITS.organisationMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="plan-phone">Phone (optional)</Field.Label>
          <Input
            id="plan-phone"
            inputMode="tel"
            value={phone}
            onValueChange={setPhone}
            maxLength={GATE_LIMITS.phoneMax}
          />
        </Field.Root>
      </div>
    </FormPanel>
  );
}
