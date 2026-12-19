import { useState } from "react";

import type { SchemeDto } from "@/lib/domain/scholarships";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { useCurrency } from "@/lib/format/currency-context";
import { blankDraft, toInput, type SchemeDraft } from "../../_lib/scheme-draft";
import { createScheme } from "../../_lib/scholarships-api";
import { SchemeFields, useDraftProblems } from "./scheme-fields";

/** Offers a scholarship: what it gives, who qualifies, which fees it touches, and how far it goes. */
export function NewSchemePanel({
  onCreated,
  onClose,
}: {
  onCreated: (scheme: SchemeDto) => void;
  onClose: () => void;
}) {
  const currency = useCurrency();
  const [draft, setDraft] = useState<SchemeDraft>(blankDraft);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const problems = useDraftProblems(draft);

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createScheme(toInput(draft, currency)));
      } catch (failure) {
        setError(
          failure instanceof Error ? failure.message : "The scholarship could not be saved.",
        );
      }
    });
  }

  return (
    <FormPanel
      title="New scholarship"
      submitLabel="Offer scholarship"
      busy={busy}
      submitDisabled={problems.length > 0}
      error={error ?? (problems.length > 0 && draft.name !== "" ? problems[0] : null)}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div className={"slatepencil-p_3"}>
        <SchemeFields
          idPrefix="new-scheme"
          draft={draft}
          locked={false}
          onChange={(patch) => setDraft((current) => ({ ...current, ...patch }))}
        />
      </div>
    </FormPanel>
  );
}
