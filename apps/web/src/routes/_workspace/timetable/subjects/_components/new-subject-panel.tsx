import { useState } from "react";

import { Text, Textarea, Form } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { createSubjects } from "../../_lib/timetable-api";
import type { Subject } from "../../_lib/types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";

/** Adds one subject, or the whole list at once: separate names with commas or new lines. */
export function NewSubjectPanel({
  onCreated,
  onClose,
}: {
  onCreated: (created: Subject[]) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [names, setNames] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function submit() {
    if (names.trim() === "") return setError(`Give the ${lower(terms.subject.one)} a name.`);
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createSubjects({ names }));
      } catch (failure) {
        setError(
          failure instanceof Error
            ? failure.message
            : `The ${lower(terms.subject.many)} could not be added.`,
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={`New ${lower(terms.subject.many)}`}
      submitLabel={`Add ${lower(terms.subject.many)}`}
      busy={busy}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="subject-names" label="Names">
          <Textarea
            resize="auto"
            maxRows={8}
            aria-label={`${terms.subject.one} names`}
            placeholder={terms.subjectExample}
            value={names}
            onValueChange={(next) => {
              setNames(next);
              setError(null);
            }}
          />
        </Form.Item>
      </div>
      <div className={"slatepencil-px_3 slatepencil-pt_2"}>
        <Text color="tertiary">Separate them with commas or put each on its own line.</Text>
      </div>
    </FormPanel>
  );
}
