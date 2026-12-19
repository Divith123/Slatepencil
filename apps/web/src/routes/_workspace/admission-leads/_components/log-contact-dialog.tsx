import { useState } from "react";

import { Button, Dialog, Field, Text, Textarea } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { logContact } from "../_lib/leads-api";
import { CHANNELS, CHANNEL_LABELS, type LeadChannel } from "../_lib/format";

/** One contact with a family, on a dialog: the channel it happened on, and a line about it. */
export function LogContactDialog({
  open,
  applicantId,
  onLogged,
  onClose,
}: {
  open: boolean;
  applicantId: string;
  onLogged: () => void;
  onClose: () => void;
}) {
  const [channel, setChannel] = useState<LeadChannel>("phone");
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function submit() {
    setBusy(true);
    setProblem(null);
    try {
      await logContact(applicantId, {
        channel,
        note: note.trim() === "" ? undefined : note.trim(),
      });
      setNote("");
      onLogged();
      onClose();
    } catch (failure) {
      setProblem(failure instanceof Error ? failure.message : "The contact could not be saved.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          setProblem(null);
          onClose();
        }
      }}
      disablePointerDismissal
    >
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>Log a contact</Dialog.Title>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
            <Field.Root>
              <Field.Label htmlFor="contact-channel">How the family was reached</Field.Label>
              <OptionSelect
                id="contact-channel"
                label="How the family was reached"
                value={channel}
                options={CHANNELS.map((value) => ({ value, label: CHANNEL_LABELS[value] }))}
                onChange={(next) => setChannel(CHANNELS.find((value) => value === next) ?? "phone")}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="contact-note">Note</Field.Label>
              <Textarea
                id="contact-note"
                resize="auto"
                maxRows={4}
                maxLength={300}
                placeholder="What was said, or what happens next"
                value={note}
                onValueChange={setNote}
              />
            </Field.Root>
            {problem ? (
              <Text color="danger" role="alert">
                {problem}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button variant="solid" color="accent" loading={busy} onClick={() => void submit()}>
            Log contact
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
