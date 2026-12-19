import { useState } from "react";

import { Callout, Field, Input, SegmentedControl, Text } from "@repo/ui";

import {
  GATE_LIMITS,
  permissionProblems,
  type PickupChildDto,
  type PickupEffect,
} from "@/lib/domain/gate";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { addPermission, authoriseGuardians, fetchChildren } from "../../_lib/gate-api";
import { NO_LIMITS, WindowEditor } from "@/routes/_components/forms/fields/window-editor";
import { useLookup } from "@/lib/lists/lookup";

/** The value of the choice that means "someone who is not among the guardians". */
const SOMEONE_ELSE = "else";
const NONE: PickupChildDto[] = [];

/**
 * Saying who may, or may not, collect a child. A guardian is picked from the child's record, or a
 * person is named by hand; the same rules the server applies are shown as the form is filled in.
 * Barring someone asks for the reason, since that is what the next person to read it will need.
 */
export function PermissionPanel({ onDone, onClose }: { onDone: () => void; onClose: () => void }) {
  const terms = useTerms();
  const [search, setSearch] = useState("");
  const children = useLookup(search, fetchChildren, NONE);
  const [childId, setChildId] = useState<string | null>(null);
  const [effect, setEffect] = useState<PickupEffect>("allow");
  const [who, setWho] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [relation, setRelation] = useState("");
  const [phone, setPhone] = useState("");
  const [idHint, setIdHint] = useState("");
  const [note, setNote] = useState("");
  const [window, setWindow] = useState(NO_LIMITS);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const child = children.find((one) => one.id === childId) ?? null;
  const guardian = child?.guardians.find((one) => one.id === who) ?? null;
  const byHand = who === SOMEONE_ELSE || (child !== null && child.guardians.length === 0);
  const personName = guardian ? guardian.name : name;
  const problems = permissionProblems({ effect, personName, note, ...window });
  const ready =
    child !== null &&
    (guardian !== null || (byHand && name.trim() !== "")) &&
    problems.length === 0;

  async function save() {
    if (!child) return;
    await runBusy(async () => {
      setError(null);
      try {
        await addPermission({
          studentId: child.id,
          effect,
          ...(guardian ? { guardianId: guardian.id } : { personName: name.trim() }),
          relation: relation.trim() || undefined,
          phone: phone.trim() || undefined,
          idHint: idHint.trim() || undefined,
          note: note.trim() || undefined,
          validFrom: window.validFrom ?? undefined,
          validUntil: window.validUntil ?? undefined,
          weekdays: window.weekdays ?? undefined,
          fromTime: window.fromTime ?? undefined,
          untilTime: window.untilTime ?? undefined,
        });
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That could not be saved.");
      }
    });
  }

  async function allGuardians() {
    if (!child) return;
    await runBusy(async () => {
      setError(null);
      try {
        await authoriseGuardians(child.id);
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title={effect === "deny" ? "Bar someone" : "Allow someone to collect"}
      submitLabel={effect === "deny" ? "Bar them" : "Allow them"}
      busy={busy}
      submitDisabled={!ready}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <SegmentedControl
          aria-label="Allow or bar"
          value={effect}
          onValueChange={(next) => setEffect(next === "deny" ? "deny" : "allow")}
          options={[
            { value: "allow", label: "May collect" },
            { value: "deny", label: "Barred" },
          ]}
        />

        <Field.Root>
          <Field.Label htmlFor="perm-search">{`Find ${lower(terms.person.one)}`}</Field.Label>
          <Input
            id="perm-search"
            value={search}
            onValueChange={setSearch}
            maxLength={80}
            placeholder="Name or number"
          />
        </Field.Root>
        <OptionSelect
          label={terms.person.one}
          value={childId}
          placeholder={`Choose ${lower(terms.person.one)}`}
          options={children.map((one) => ({
            value: one.id,
            label: [one.name, one.admissionNumber, one.className].filter(Boolean).join(" · "),
          }))}
          onChange={(next) => {
            setChildId(next);
            setWho(null);
          }}
        />

        {child ? (
          <>
            {child.guardians.length > 0 ? (
              <OptionSelect
                label="Who"
                value={who}
                placeholder="Choose from their family"
                options={[
                  ...child.guardians.map((one) => ({
                    value: one.id,
                    label: [one.name, one.relation].filter(Boolean).join(" · "),
                  })),
                  { value: SOMEONE_ELSE, label: "Someone else" },
                ]}
                onChange={setWho}
              />
            ) : (
              <Text color="tertiary">{`No one is on this ${lower(terms.person.one)}'s family record, so name the person.`}</Text>
            )}
            {byHand ? (
              <>
                <Field.Root>
                  <Field.Label htmlFor="perm-name">Their name</Field.Label>
                  <Input
                    id="perm-name"
                    value={name}
                    onValueChange={setName}
                    maxLength={GATE_LIMITS.nameMax}
                  />
                </Field.Root>
                <Field.Root>
                  <Field.Label htmlFor="perm-relation">Relation (optional)</Field.Label>
                  <Input
                    id="perm-relation"
                    value={relation}
                    onValueChange={setRelation}
                    maxLength={GATE_LIMITS.relationMax}
                  />
                </Field.Root>
                <Field.Root>
                  <Field.Label htmlFor="perm-phone">Phone (optional)</Field.Label>
                  <Input
                    id="perm-phone"
                    inputMode="tel"
                    value={phone}
                    onValueChange={setPhone}
                    maxLength={GATE_LIMITS.phoneMax}
                  />
                </Field.Root>
              </>
            ) : null}

            {effect === "allow" ? (
              <Field.Root>
                <Field.Label htmlFor="perm-id">What the gate should check (optional)</Field.Label>
                <Input
                  id="perm-id"
                  value={idHint}
                  onValueChange={setIdHint}
                  maxLength={GATE_LIMITS.idHintMax}
                  placeholder="Aadhaar ending 4821"
                />
                <Text color="tertiary">Say what to look at, never write a full number.</Text>
              </Field.Root>
            ) : (
              <Callout
                variant="error"
                width="full"
                title={`The gate will never hand them this ${lower(terms.person.one)}`}
                description="A bar beats every permission they hold, and a supervisor cannot override it. Say why, below."
              />
            )}

            <Field.Root>
              <Field.Label htmlFor="perm-note">
                {effect === "deny" ? "Why they are barred (required)" : "Note (optional)"}
              </Field.Label>
              <Input
                id="perm-note"
                value={note}
                onValueChange={setNote}
                maxLength={GATE_LIMITS.noteMax}
              />
            </Field.Root>

            <WindowEditor value={window} onChange={setWindow} />

            {problems.length > 0 && (guardian !== null || name.trim() !== "") ? (
              <Text color="danger" role="alert">
                {problems.join(" ")}
              </Text>
            ) : null}

            {effect === "allow" && child.guardians.length > 0 ? (
              <Callout
                variant="info"
                width="full"
                title="Or allow their whole family at once"
                description="Everyone on their family record, with no limits. Anyone barred stays barred."
                action={{ label: "Allow their family", onClick: () => void allGuardians() }}
              />
            ) : null}
          </>
        ) : null}
      </div>
    </FormPanel>
  );
}
