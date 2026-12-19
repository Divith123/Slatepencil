import { useState } from "react";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { NameAndDatesFields } from "@/routes/_components/forms/fields/name-and-dates-fields";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { createYear } from "../../_lib/academic-api";
import type { YearDetail, YearSuggestion } from "../../_lib/types";

/** A form for a new academic year, in the panel, starting from the twelve months that follow the last one. */
export function NewYearPanel({
  suggestion,
  onCreated,
  onClose,
}: {
  suggestion: YearSuggestion | null;
  onCreated: (year: YearDetail) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [name, setName] = useState("");
  const [start, setStart] = useState<string | null>(suggestion?.startDate ?? null);
  const [end, setEnd] = useState<string | null>(suggestion?.endDate ?? null);
  const { busy, runBusy, error, setError, firstRef } = useFormState();
  const one = lower(terms.academicYear.one);

  async function submit() {
    if (!start || !end) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createYear({ name, startDate: start, endDate: end }));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : `The ${one} could not be added.`);
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={`New ${one}`}
      submitLabel={`Add ${one}`}
      busy={busy}
      submitDisabled={!start || !end}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <NameAndDatesFields
          nameLabel={`${terms.academicYear.one} name`}
          namePlaceholder={suggestion?.name ?? "2026–27"}
          maxLength={60}
          name={name}
          onName={setName}
          start={start}
          onStart={setStart}
          end={end}
          onEnd={setEnd}
          firstRef={firstRef}
        />
      </div>
    </FormPanel>
  );
}
