import { useEffect, useState } from "react";

import {
  EVENT_TYPES,
  INTEGRATION_LIMITS,
  webhookProblems,
  type IssuedSecretDto,
  type WebhookDto,
} from "@/lib/domain/integrations";
import { Button, Checkbox, Dialog, Field, Input, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { createHook, saveHook, type HookFields } from "../../_lib/integrations-api";
import type { Member } from "@/lib/directory/members";

const blank = (me: string): HookFields => ({ name: "", url: "", events: [], ownerId: me });

const fieldsOf = (hook: WebhookDto): HookFields => ({
  name: hook.name,
  url: hook.url,
  events: [...hook.events],
  ownerId: hook.owner?.id ?? null,
});

/**
 * Adds a webhook, or changes one: where it is sent, what it is told about, and who is told when it
 * stops working. The signing secret is not here; it is shown once when the webhook is made.
 */
export function HookDialog({
  open,
  hook,
  members,
  me,
  allowInsecure,
  onClose,
  onMade,
  onSaved,
}: {
  open: boolean;
  /** The webhook being changed, or null to add one. */
  hook: WebhookDto | null;
  members: readonly Member[];
  me: string;
  allowInsecure: boolean;
  onClose: () => void;
  onMade: (issued: IssuedSecretDto) => void;
  onSaved: (hook: WebhookDto) => void;
}) {
  const say = usePhrase();
  const [draft, setDraft] = useState<HookFields>(() => blank(me));
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    if (!open) return;
    setDraft(hook ? fieldsOf(hook) : blank(me));
    setError(null);
  }, [open, hook, me]);

  const patch = (change: Partial<HookFields>) => setDraft((current) => ({ ...current, ...change }));
  const problem = webhookProblems(
    { ...draft, events: draft.events as never },
    { allowInsecure },
  )[0];
  const toggle = (event: string, on: boolean) =>
    patch({ events: on ? [...draft.events, event] : draft.events.filter((one) => one !== event) });

  const save = () =>
    runBusy(async () => {
      setError(null);
      try {
        if (hook) onSaved(await saveHook(hook.id, draft));
        else onMade(await createHook(draft));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The webhook could not be saved.");
      }
    });

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>{hook ? hook.name : "New webhook"}</Dialog.Title>
          <Dialog.Description>
            Another system is told the moment something happens. Each message is signed so it can be
            trusted, and it carries ids only: the system reads the record with a key.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
            <Field.Root>
              <Field.Label htmlFor="hook-name">What receives it</Field.Label>
              <Input
                id="hook-name"
                autoComplete="off"
                placeholder="The accounts system"
                maxLength={INTEGRATION_LIMITS.name}
                value={draft.name}
                onValueChange={(name) => patch({ name })}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="hook-url">Address it is sent to</Field.Label>
              <Input
                id="hook-url"
                type="url"
                autoComplete="off"
                placeholder="https://example.com/hooks/slatepencil"
                maxLength={INTEGRATION_LIMITS.url}
                value={draft.url}
                onValueChange={(url) => patch({ url })}
              />
              <Field.Description>
                {allowInsecure
                  ? "https is expected. This server also accepts http, for trying things out."
                  : "It has to start with https://."}
              </Field.Description>
            </Field.Root>
            <fieldset className={"slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"}>
              <Text render={<legend />} weight="medium">
                What it is told about
              </Text>
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-mt_2"
                }
              >
                {EVENT_TYPES.map((event) => (
                  <Checkbox
                    key={event.id}
                    variant="soft"
                    checked={draft.events.includes(event.id)}
                    onCheckedChange={(on) => toggle(event.id, on)}
                  >
                    {say(event.label)}
                  </Checkbox>
                ))}
              </div>
            </fieldset>
            <Field.Root>
              <Field.Label htmlFor="hook-owner">Who is told if it stops working</Field.Label>
              <OptionSelect
                id="hook-owner"
                value={draft.ownerId}
                options={members.map((one) => ({ value: one.id, label: one.name }))}
                onChange={(ownerId) => patch({ ownerId })}
              />
            </Field.Root>
            {error ? (
              <Text color="danger" role="alert">
                {error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={problem !== undefined}
            onClick={() => void save()}
          >
            {hook ? "Save" : "Add webhook"}
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
