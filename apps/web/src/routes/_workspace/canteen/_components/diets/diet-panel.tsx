import { useState } from "react";

import { Callout, Checkbox, Field, Input, Text, Textarea } from "@repo/ui";

import { CANTEEN_LIMITS, type Allergen, type Diet, type DietDto } from "@/lib/domain/canteen";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { fetchDiets, saveDiet } from "../../_lib/canteen-api";
import { allergenOptions, dietOptions } from "../../_lib/words";
import { useLookup } from "@/lib/lists/lookup";

const NONE: DietDto[] = [];

const findDiets = (text: string, signal: AbortSignal) =>
  fetchDiets(text, 0, CANTEEN_LIMITS.lookupMax, signal).then((page) => page.diets);

/**
 * What someone must not eat and the diets they follow. Every sale at the counter is checked
 * against this, so it is changed deliberately: the panel shows what is on record first, and the
 * change is logged with who made it. With no one given, it finds them first and reads their record,
 * so an existing one is never written over without being seen.
 */
export function DietPanel({
  diet,
  onDone,
  onClose,
}: {
  diet: DietDto | null;
  onDone: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [chosen, setChosen] = useState<DietDto | null>(diet);
  const [search, setSearch] = useState("");
  const matches = useLookup(
    search,
    findDiets,
    NONE,
    diet === null && search.trim().length >= CANTEEN_LIMITS.lookupMin,
  );
  const [allergens, setAllergens] = useState<Allergen[]>(diet?.allergens ?? []);
  const [diets, setDiets] = useState<Diet[]>(diet?.diets ?? []);
  const [note, setNote] = useState(diet?.note ?? "");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  function choose(id: string | null) {
    const next = matches.find((one) => one.studentId === id) ?? null;
    setChosen(next);
    setAllergens(next?.allergens ?? []);
    setDiets(next?.diets ?? []);
    setNote(next?.note ?? "");
  }

  async function save() {
    if (!chosen) return;
    await runBusy(async () => {
      setError(null);
      try {
        await saveDiet(chosen.studentId, { allergens, diets, note: note.trim() });
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That record could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title={diet ? "Diet record" : "Add a diet record"}
      submitLabel="Save"
      busy={busy}
      submitDisabled={chosen === null}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        {diet === null ? (
          <>
            <Field.Root>
              <Field.Label htmlFor="diet-search">{`Find ${lower(terms.person.one)}`}</Field.Label>
              <Input
                id="diet-search"
                value={search}
                onValueChange={setSearch}
                maxLength={80}
                placeholder={`Name or ${lower(terms.idNumber)}`}
              />
            </Field.Root>
            <OptionSelect
              label={`Choose the ${lower(terms.person.one)}`}
              value={chosen?.studentId ?? null}
              placeholder={`Choose ${lower(terms.person.one)}`}
              options={matches.map((one) => ({
                value: one.studentId,
                label: [one.name, one.admissionNumber, one.className].filter(Boolean).join(" · "),
              }))}
              onChange={choose}
            />
          </>
        ) : (
          <Text weight="medium">{diet.name}</Text>
        )}

        {chosen ? (
          <>
            <Callout
              variant="info"
              width="full"
              title="The counter sees this, but not the note"
              description="Every sale is checked against these lists. A dish that does not suit is not sold, and nobody at the counter can override that. The note is only for people who may see diet records."
            />
            <Field.Root>
              <Field.Label>Must not eat</Field.Label>
              <Checkbox.Group
                aria-label="Must not eat"
                options={allergenOptions}
                value={allergens}
                onValueChange={(next) => setAllergens(next as Allergen[])}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label>Follows</Field.Label>
              <Checkbox.Group
                aria-label="Follows"
                options={dietOptions}
                value={diets}
                onValueChange={(next) => setDiets(next as Diet[])}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="diet-note">Note (optional)</Field.Label>
              <Textarea
                id="diet-note"
                resize="auto"
                maxRows={5}
                maxLength={CANTEEN_LIMITS.dietNoteMax}
                value={note}
                onValueChange={setNote}
              />
            </Field.Root>
            <Text color="tertiary">Taking everything off, and the note, removes the record.</Text>
          </>
        ) : null}
      </div>
    </FormPanel>
  );
}
