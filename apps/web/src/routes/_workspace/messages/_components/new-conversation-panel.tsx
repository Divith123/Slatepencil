import { useState } from "react";

import { MESSAGE_LIMITS, messageProblems, type ConversationDetailDto } from "@/lib/domain/messages";
import { Checkbox, Field, Input, Text, Textarea } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { StudentField } from "@/routes/_components/forms/fields/student-field";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { startConversation } from "../_lib/messages-api";
import type { StudentSummary } from "@/lib/directory/students";

/**
 * Starts a conversation with the adults responsible for one child. They read it in the portal and
 * are emailed that it is waiting; the email never carries the message.
 */
export function NewConversationPanel({
  onCreated,
  onClose,
}: {
  onCreated: (conversation: ConversationDetailDto) => void;
  onClose: () => void;
}) {
  const say = usePhrase();
  const [person, setPerson] = useState<StudentSummary | null>(null);
  const [subject, setSubject] = useState("");
  const [body, setBody] = useState("");
  const [urgent, setUrgent] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const problems = messageProblems({ subject, body });

  async function save() {
    if (person === null) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await startConversation({
            studentId: person.id,
            subject: subject.trim(),
            body: body.trim(),
            urgent,
            needsAcknowledgement: confirm,
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The message could not be sent.");
      }
    });
  }

  return (
    <FormPanel
      title="New message"
      submitLabel="Send message"
      busy={busy}
      submitDisabled={person === null || problems.length > 0}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <StudentField id="new-message-person" value={person} onChange={setPerson} />
        <Text color="tertiary">{say("It goes to the {guardian.many} of this {person}.")}</Text>
        <Field.Root>
          <Field.Label htmlFor="new-message-subject">Topic</Field.Label>
          <Input
            id="new-message-subject"
            autoComplete="off"
            maxLength={MESSAGE_LIMITS.subject}
            value={subject}
            onValueChange={setSubject}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="new-message-body">Message</Field.Label>
          <Textarea
            id="new-message-body"
            resize="auto"
            maxRows={10}
            maxLength={MESSAGE_LIMITS.body}
            value={body}
            onValueChange={setBody}
          />
        </Field.Root>
        <Checkbox variant="soft" checked={urgent} onCheckedChange={setUrgent}>
          Urgent
        </Checkbox>
        <Checkbox variant="soft" checked={confirm} onCheckedChange={setConfirm}>
          Ask them to confirm they have read it
        </Checkbox>
      </div>
    </FormPanel>
  );
}
