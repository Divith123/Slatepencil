import { useEffect, useState, type ReactNode } from "react";

import {
  API_SCOPES,
  INTEGRATION_LIMITS,
  type ClientDto,
  type IssuedKeyDto,
} from "@/lib/domain/integrations";
import { Button, Checkbox, DatePicker, Dialog, Field, Input, Text, Textarea } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { createKey, saveKey } from "../../_lib/integrations-api";
import type { Member } from "@/lib/directory/members";

interface Draft {
  name: string;
  description: string;
  scopes: string[];
  expiresOn: string | null;
  ownerId: string | null;
}

const blank = (me: string): Draft => ({
  name: "",
  description: "",
  scopes: [],
  expiresOn: null,
  ownerId: me,
});

const draftOf = (client: ClientDto): Draft => ({
  name: client.name,
  description: client.description,
  scopes: [...client.scopes],
  expiresOn: client.expiresOn,
  ownerId: client.owner?.id ?? null,
});

/**
 * Makes a key, or changes one: what it is for, what it may read, when it ends and who answers for
 * it. A key that was made can have its name, reach, last day and owner changed, never the key itself.
 */
export function KeyDialog({
  open,
  client,
  members,
  me,
  onClose,
  onIssued,
  onSaved,
  children,
}: {
  open: boolean;
  /** The key being changed, or null to make one. */
  client: ClientDto | null;
  members: readonly Member[];
  me: string;
  onClose: () => void;
  onIssued: (issued: IssuedKeyDto) => void;
  onSaved: (client: ClientDto) => void;
  /** What can be done to a key that is out, shown under its fields. */
  children?: ReactNode;
}) {
  const say = usePhrase();
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const [draft, setDraft] = useState<Draft>(() => blank(me));
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const locked = client?.status === "revoked";

  useEffect(() => {
    if (!open) return;
    setDraft(client ? draftOf(client) : blank(me));
    setError(null);
  }, [open, client, me]);

  const patch = (change: Partial<Draft>) => setDraft((current) => ({ ...current, ...change }));
  const toggle = (scope: string, on: boolean) =>
    patch({
      scopes: on ? [...draft.scopes, scope] : draft.scopes.filter((one) => one !== scope),
    });

  const save = () =>
    runBusy(async () => {
      setError(null);
      try {
        if (client) onSaved(await saveKey(client.id, draft));
        else onIssued(await createKey(draft));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The key could not be saved.");
      }
    });

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>{client ? client.name : "New key"}</Dialog.Title>
          <Dialog.Description>
            {client
              ? "Change what it may read, when it ends, or who answers for it."
              : "A key lets another system read part of your records. It can read, never change."}
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
            <Field.Root>
              <Field.Label htmlFor="key-name">What it is for</Field.Label>
              <Input
                id="key-name"
                autoComplete="off"
                placeholder="The library system"
                maxLength={INTEGRATION_LIMITS.name}
                disabled={locked}
                value={draft.name}
                onValueChange={(name) => patch({ name })}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="key-description">Notes (optional)</Field.Label>
              <Textarea
                id="key-description"
                rows={2}
                maxLength={INTEGRATION_LIMITS.description}
                disabled={locked}
                value={draft.description}
                onValueChange={(description) => patch({ description })}
              />
            </Field.Root>
            <fieldset className={"slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"}>
              <Text render={<legend />} weight="medium">
                What it may read
              </Text>
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-mt_2"
                }
              >
                {API_SCOPES.map((scope) => (
                  <div key={scope.id} className={"slatepencil-d_flex slatepencil-flex-d_column"}>
                    <Checkbox
                      variant="soft"
                      disabled={locked}
                      checked={draft.scopes.includes(scope.id)}
                      onCheckedChange={(on) => toggle(scope.id, on)}
                    >
                      {say(scope.label)}
                    </Checkbox>
                    <Text color="tertiary" className={"slatepencil-ps_6"}>
                      {say(scope.detail)}
                    </Text>
                  </div>
                ))}
              </div>
            </fieldset>
            <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
              <Field.Root>
                <Field.Label htmlFor="key-ends">Last day it works</Field.Label>
                <DatePicker
                  id="key-ends"
                  dateFormat={dateOrder}
                  weekStartsOn={1}
                  placeholder={datePlaceholder}
                  disabled={locked}
                  value={draft.expiresOn}
                  onChange={(expiresOn) => patch({ expiresOn })}
                />
                <Field.Description>Leave empty for no end. At most two years.</Field.Description>
              </Field.Root>
              <Field.Root>
                <Field.Label htmlFor="key-owner">Who answers for it</Field.Label>
                <OptionSelect
                  id="key-owner"
                  value={draft.ownerId}
                  disabled={locked}
                  options={members.map((one) => ({ value: one.id, label: one.name }))}
                  onChange={(ownerId) => patch({ ownerId })}
                />
              </Field.Root>
            </div>
            {error ? (
              <Text color="danger" role="alert">
                {error}
              </Text>
            ) : null}
            {children}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>{locked ? "Close" : "Cancel"}</Dialog.Close>
          {locked ? null : (
            <Button
              variant="solid"
              color="accent"
              loading={busy}
              disabled={draft.name.trim() === "" || draft.scopes.length === 0}
              onClick={() => void save()}
            >
              {client ? "Save" : "Make key"}
            </Button>
          )}
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
