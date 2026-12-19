import { useState } from "react";

import { SCHOLARSHIP_LIMITS, type AwardDetailDto, type SchemeDto } from "@/lib/domain/scholarships";
import { Field, Text, Textarea } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StudentField } from "@/routes/_components/forms/fields/student-field";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { raiseAward } from "../../_lib/scholarships-api";
import type { StudentSummary } from "@/lib/directory/students";

/**
 * Asks for a scholarship for one person. It takes nothing off any fee until someone else approves
 * it, and the reason given here is what that person reads.
 */
export function NewAwardPanel({
  schemes,
  initialSchemeId,
  onCreated,
  onClose,
}: {
  /** The scholarships that take applications. */
  schemes: readonly SchemeDto[];
  initialSchemeId?: string;
  onCreated: (award: AwardDetailDto) => void;
  onClose: () => void;
}) {
  const say = usePhrase();
  const [schemeId, setSchemeId] = useState<string | null>(
    initialSchemeId && schemes.some((one) => one.id === initialSchemeId)
      ? initialSchemeId
      : schemes.length === 1
        ? (schemes[0]?.id ?? null)
        : null,
  );
  const [person, setPerson] = useState<StudentSummary | null>(null);
  const [statement, setStatement] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const chosen = schemes.find((one) => one.id === schemeId);

  async function save() {
    if (schemeId === null || person === null) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await raiseAward({ schemeId, studentId: person.id, statement: statement.trim() }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The application could not be made.");
      }
    });
  }

  return (
    <FormPanel
      title="New application"
      submitLabel="Apply"
      busy={busy}
      submitDisabled={schemeId === null || person === null || statement.trim().length < 3}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <OptionSelect
          label="Scholarship"
          value={schemeId}
          placeholder="Choose a scholarship"
          options={schemes.map((one) => ({ value: one.id, label: one.name }))}
          onChange={setSchemeId}
        />
        {chosen?.eligibility ? (
          <Text color="tertiary">{`Who qualifies: ${chosen.eligibility}`}</Text>
        ) : null}
        <StudentField id="new-award-person" value={person} onChange={setPerson} />
        <Field.Root>
          <Field.Label htmlFor="new-award-statement">Why they qualify</Field.Label>
          <Textarea
            id="new-award-statement"
            resize="auto"
            maxRows={8}
            maxLength={SCHOLARSHIP_LIMITS.statement}
            placeholder="What was seen to show it, such as a result or a letter"
            value={statement}
            onValueChange={setStatement}
          />
        </Field.Root>
        <Text color="tertiary">
          {say(
            "Someone other than you decides it. Nothing comes off the {person}'s fees until it is approved.",
          )}
        </Text>
      </div>
    </FormPanel>
  );
}
