import { useState } from "react";

import { QUESTION_LIMITS, type BlueprintDto } from "@/lib/domain/questions";
import { Field, Input, Text } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { createBlueprint } from "../../_lib/blueprints/blueprints-api";
import type { SubjectChoice } from "../../_lib/types";
import { SubjectSelect, useChosenSubject } from "../subject-controls";

/** Starts a blueprint as a draft. Its rules are written on its own page, where they can be saved as often as needed. */
export function NewBlueprintPanel({
  subjects,
  initialSubjectId,
  onCreated,
  onClose,
}: {
  subjects: readonly SubjectChoice[];
  initialSubjectId?: string;
  onCreated: (blueprint: BlueprintDto) => void;
  onClose: () => void;
}) {
  const [subjectId, setSubjectId] = useChosenSubject(subjects, initialSubjectId);
  const [name, setName] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    if (subjectId === null) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createBlueprint(subjectId, { name: name.trim(), rules: [] }));
      } catch (failure) {
        setError(
          failure instanceof Error ? failure.message : "The blueprint could not be started.",
        );
      }
    });
  }

  return (
    <FormPanel
      title="New blueprint"
      submitLabel="Start blueprint"
      busy={busy}
      submitDisabled={subjectId === null || name.trim() === ""}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <SubjectSelect subjects={subjects} value={subjectId} onChange={setSubjectId} />
        <Field.Root>
          <Field.Label htmlFor="new-blueprint-name">Name</Field.Label>
          <Input
            id="new-blueprint-name"
            value={name}
            maxLength={QUESTION_LIMITS.name}
            autoComplete="off"
            placeholder="e.g. Term 1 test"
            onValueChange={setName}
          />
        </Field.Root>
        <Text color="tertiary">
          A blueprint says how many questions a paper takes, by tag and level. Another person
          approves it before any paper is drawn from it.
        </Text>
      </div>
    </FormPanel>
  );
}
