import { useState } from "react";

import { Input, Form } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { createPeriod } from "../../_lib/timetable-api";
import type { Period } from "../../_lib/types";
import { KindField, TimeField, kindOf } from "./period-fields";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";

/** Adds one slot to the school day: a lesson or a break, with when it starts and ends. */
export function NewPeriodPanel({
  onCreated,
  onClose,
}: {
  onCreated: (created: Period) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [name, setName] = useState("");
  const [startTime, setStartTime] = useState<string | null>(null);
  const [endTime, setEndTime] = useState<string | null>(null);
  const [kind, setKind] = useState(kindOf(false));
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function submit() {
    if (name.trim() === "") return setError(`Give the ${lower(terms.period.one)} a name.`);
    if (startTime === null || endTime === null) return setError("Enter when it starts and ends.");
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createPeriod({ name: name.trim(), startTime, endTime, isBreak: kind === "break" }),
        );
      } catch (failure) {
        setError(
          failure instanceof Error
            ? failure.message
            : `The ${lower(terms.period.one)} could not be added.`,
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={`New ${lower(terms.period.one)}`}
      submitLabel={`Add ${lower(terms.period.one)}`}
      busy={busy}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="period-name" label="Name">
          <Input
            autoComplete="off"
            aria-label={`${terms.period.one} name`}
            placeholder={`${terms.period.one} 1`}
            value={name}
            onValueChange={(next) => {
              setName(next);
              setError(null);
            }}
          />
        </Form.Item>
        <TimeField label="Starts" value={startTime} onChange={setStartTime} />
        <TimeField label="Ends" value={endTime} onChange={setEndTime} />
        <KindField value={kind} onChange={setKind} />
      </div>
    </FormPanel>
  );
}
