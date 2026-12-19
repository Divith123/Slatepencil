import { useState } from "react";

import { FORM_KINDS, FORM_LIMITS, type FormDetailDto, type FormKind } from "@/lib/domain/forms";
import { Field, Input, Radio, RadioGroup, Text } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { createForm } from "../../_lib/forms-api";

/** Starts a form as a draft, nobody sees it until it is sent. The questions are written on its page. */
export function NewFormPanel({
  onCreated,
  onClose,
}: {
  onCreated: (form: FormDetailDto) => void;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const [kind, setKind] = useState<FormKind>("form");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(await createForm({ name: name.trim(), kind }));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The form could not be started.");
      }
    });
  }

  return (
    <FormPanel
      title="New form"
      submitLabel="Start form"
      busy={busy}
      submitDisabled={name.trim() === ""}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="new-form-name">Name</Field.Label>
          <Input
            id="new-form-name"
            autoComplete="off"
            maxLength={FORM_LIMITS.name}
            placeholder="e.g. Trip permission"
            value={name}
            onValueChange={setName}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label render={<span id="new-form-kind" />} nativeLabel={false}>
            What kind is it
          </Field.Label>
          <RadioGroup
            aria-labelledby="new-form-kind"
            value={kind}
            onValueChange={(next) => setKind(next as FormKind)}
            className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
          >
            {FORM_KINDS.map((one) => (
              <Radio key={one.id} value={one.id}>
                <span className={"slatepencil-d_flex slatepencil-flex-d_column"}>
                  <Text weight="medium" render={<span />}>
                    {one.label}
                  </Text>
                  <Text color="tertiary" render={<span />}>
                    {one.hint}
                  </Text>
                </span>
              </Radio>
            ))}
          </RadioGroup>
        </Field.Root>
      </div>
    </FormPanel>
  );
}
