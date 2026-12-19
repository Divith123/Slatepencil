import { useState } from "react";

import { Button, LightIconButton, IconPencil, Text, Textarea } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

/**
 * The message of a notice: read as written, with its line breaks, and changed in place. Pressing
 * the pencil opens a box; saving sends the new text, cancelling puts the old back.
 */
export function BodyEditor({
  value,
  editable,
  onSave,
}: {
  value: string;
  editable: boolean;
  onSave: (next: string) => Promise<void>;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    if (draft === null) return;
    await runBusy(async () => {
      setError(null);
      try {
        if (draft !== value) await onSave(draft);
        setDraft(null);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That did not work. Try again.");
      }
    });
  }

  if (draft !== null) {
    return (
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
        }
      >
        <Textarea
          size="sm"
          resize="auto"
          maxRows={16}
          aria-label="Message"
          value={draft}
          onValueChange={(next) => {
            setDraft(next);
            setError(null);
          }}
        />
        {error ? (
          <Text color="danger" role="alert">
            {error}
          </Text>
        ) : null}
        <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
          <Button size="sm" disabled={busy} onClick={() => setDraft(null)}>
            Cancel
          </Button>
          <Button
            size="sm"
            variant="solid"
            color="accent"
            loading={busy}
            onClick={() => void save()}
          >
            Save message
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div
      className={"slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3"}
    >
      <div
        className={
          "slatepencil-min-w_0px slatepencil-flex_1 slatepencil-white-space_pre-wrap slatepencil-ov-wrap_break-word"
        }
      >
        {value === "" ? (
          <Text color="tertiary">No message yet</Text>
        ) : (
          <Text render={<p className={"slatepencil-m_0"} />}>{value}</Text>
        )}
      </div>
      {editable ? (
        <LightIconButton
          size="sm"
          emphasis="subtle"
          aria-label="Edit message"
          onClick={() => setDraft(value)}
        >
          <IconPencil />
        </LightIconButton>
      ) : null}
    </div>
  );
}
