import { useState } from "react";

import { Field, Input, Text } from "@repo/ui";

import type { CandidateDto } from "@/lib/domain/hostel";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { useBusy } from "@/lib/ui/busy";
import { checkIn, fetchCandidates } from "../../_lib/hostel-api";
import type { FreeBed } from "../../_lib/places";
import { useLookup } from "@/lib/lists/lookup";

/** Giving a bed to someone: find them by name or number, then choose one of the beds that are free. */
const NONE: CandidateDto[] = [];

export function CheckInPanel({
  beds,
  onDone,
  onClose,
}: {
  beds: FreeBed[];
  onDone: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [search, setSearch] = useState("");
  const people = useLookup(search, fetchCandidates, NONE);
  const [personId, setPersonId] = useState<string | null>(null);
  const [bedId, setBedId] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    if (!personId || !bedId) return;
    await runBusy(async () => {
      setError(null);
      try {
        await checkIn({ studentId: personId, bedId });
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That bed could not be given.");
      }
    });
  }

  return (
    <FormPanel
      title="Give a bed"
      submitLabel="Give bed"
      busy={busy}
      submitDisabled={personId === null || bedId === null}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="resident-search">Find by name or number</Field.Label>
          <Input id="resident-search" value={search} onValueChange={setSearch} maxLength={80} />
        </Field.Root>
        <OptionSelect
          label={terms.person.one}
          value={personId}
          placeholder={`Choose ${lower(terms.person.one)}`}
          options={people.map((one) => ({
            value: one.id,
            label: one.detail ? `${one.name} (${one.detail})` : one.name,
          }))}
          onChange={setPersonId}
        />
        {people.length === 0 ? (
          <Text color="tertiary">
            {`No ${lower(terms.person.many)} without a bed match this search.`}
          </Text>
        ) : null}
        <OptionSelect
          label="Bed"
          value={bedId}
          placeholder={beds.length === 0 ? "No free beds" : "Choose a bed"}
          options={beds.map((one) => ({ value: one.id, label: one.label }))}
          disabled={beds.length === 0}
          onChange={setBedId}
        />
        {beds.length === 0 ? (
          <Text color="tertiary">
            Every bed is in use or switched off. Add beds under Rooms &amp; beds first.
          </Text>
        ) : null}
      </div>
    </FormPanel>
  );
}
