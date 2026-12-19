import { useState } from "react";
import type { SyllabusDetailDto } from "@/lib/domain/curriculum";
import { Text } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { createSyllabus } from "../_lib/curriculum-api";

/**
 * Starts a syllabus for a lesson on the timetable that has none this year. Only the person's own
 * lessons are offered, or every one to someone who oversees teaching.
 */
export function NewSyllabusPanel({
  yearId,
  yearName,
  pairs,
  onCreated,
  onClose,
}: {
  yearId: string;
  yearName: string;
  pairs: { classId: string; className: string; subjectId: string; subjectName: string }[];
  onCreated: (syllabus: SyllabusDetailDto) => void;
  onClose: () => void;
}) {
  const say = usePhrase();
  const [chosen, setChosen] = useState<string | null>(
    pairs.length === 1 ? `${pairs[0]?.classId}:${pairs[0]?.subjectId}` : null,
  );
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    const pair = pairs.find((one) => `${one.classId}:${one.subjectId}` === chosen);
    if (!pair) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createSyllabus(pair.classId, pair.subjectId, yearId));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The syllabus could not be added.");
      }
    });
  }

  return (
    <FormPanel
      title="New syllabus"
      submitLabel="Start planning"
      busy={busy}
      submitDisabled={chosen === null}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <OptionSelect
          label={say("{Subject} and {group}")}
          value={chosen}
          placeholder="Choose what to plan"
          options={pairs.map((one) => ({
            value: `${one.classId}:${one.subjectId}`,
            label: `${one.subjectName}, ${one.className}`,
          }))}
          onChange={setChosen}
        />
        <Text color="tertiary">
          {say(
            `For ${yearName}. Only lessons on the timetable with no syllabus yet are listed; it starts as a draft nobody else follows until it is published.`,
          )}
        </Text>
      </div>
    </FormPanel>
  );
}
