import { useState } from "react";

import { Field, Input, SegmentedControl, Text } from "@repo/ui";

import { GATE_LIMITS, readPass } from "@/lib/domain/gate";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useBusy } from "@/lib/ui/busy";
import { arriveWithPass, signIn } from "../../_lib/gate-api";

type Way = "walk-in" | "pass";

/**
 * Letting a visitor in: by their pass if they have one, or by hand if they walked in. A pass fills
 * in who they are and whom they are seeing, so the officer only adds the badge and what they looked
 * at; the server checks the pass and says why if it cannot be used.
 */
export function SignInPanel({ onDone, onClose }: { onDone: () => void; onClose: () => void }) {
  const [way, setWay] = useState<Way>("walk-in");
  const [pass, setPass] = useState("");
  const [name, setName] = useState("");
  const [phone, setPhone] = useState("");
  const [organisation, setOrganisation] = useState("");
  const [purpose, setPurpose] = useState("");
  const [host, setHost] = useState("");
  const [badge, setBadge] = useState("");
  const [idSeen, setIdSeen] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const withPass = way === "pass";
  const passOk = readPass(pass) !== null;
  const ready = withPass ? passOk : name.trim() !== "" && purpose.trim() !== "";

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        if (withPass) {
          await arriveWithPass({
            pass,
            badgeNo: badge.trim() || undefined,
            idSeen: idSeen.trim() || undefined,
          });
        } else {
          await signIn({
            visitorName: name.trim(),
            visitorPhone: phone.trim() || undefined,
            organisation: organisation.trim() || undefined,
            purpose: purpose.trim(),
            hostName: host.trim() || undefined,
            badgeNo: badge.trim() || undefined,
            idSeen: idSeen.trim() || undefined,
          });
        }
        onDone();
      } catch (failure) {
        setError(
          failure instanceof Error ? failure.message : "That visitor could not be signed in.",
        );
      }
    });
  }

  return (
    <FormPanel
      title="Sign a visitor in"
      submitLabel="Sign in"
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
          aria-label="How they are coming in"
          value={way}
          onValueChange={(next) => {
            setWay(next === "pass" ? "pass" : "walk-in");
            setError(null);
          }}
          options={[
            { value: "walk-in", label: "No pass" },
            { value: "pass", label: "With a pass" },
          ]}
        />

        {withPass ? (
          <Field.Root>
            <Field.Label htmlFor="visit-pass">Their pass</Field.Label>
            <Input
              id="visit-pass"
              value={pass}
              onValueChange={(next) => setPass(next.toUpperCase())}
              maxLength={20}
              autoComplete="off"
              autoCapitalize="characters"
              spellCheck={false}
              placeholder="XXXX-XXXX-XXXX"
            />
            {pass !== "" && !passOk ? (
              <Text color="tertiary">{`A pass has ${GATE_LIMITS.passLength} letters and numbers.`}</Text>
            ) : null}
          </Field.Root>
        ) : (
          <>
            <Field.Root>
              <Field.Label htmlFor="visit-name">Name</Field.Label>
              <Input
                id="visit-name"
                value={name}
                onValueChange={setName}
                maxLength={GATE_LIMITS.nameMax}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="visit-purpose">What it is for</Field.Label>
              <Input
                id="visit-purpose"
                value={purpose}
                onValueChange={setPurpose}
                maxLength={GATE_LIMITS.purposeMax}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="visit-host">Whom they are seeing (optional)</Field.Label>
              <Input
                id="visit-host"
                value={host}
                onValueChange={setHost}
                maxLength={GATE_LIMITS.hostMax}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="visit-organisation">Organisation (optional)</Field.Label>
              <Input
                id="visit-organisation"
                value={organisation}
                onValueChange={setOrganisation}
                maxLength={GATE_LIMITS.organisationMax}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="visit-phone">Phone (optional)</Field.Label>
              <Input
                id="visit-phone"
                inputMode="tel"
                value={phone}
                onValueChange={setPhone}
                maxLength={GATE_LIMITS.phoneMax}
              />
            </Field.Root>
          </>
        )}

        <Field.Root>
          <Field.Label htmlFor="visit-badge">Badge number (optional)</Field.Label>
          <Input
            id="visit-badge"
            value={badge}
            onValueChange={setBadge}
            maxLength={GATE_LIMITS.badgeMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="visit-id">What you looked at (optional)</Field.Label>
          <Input
            id="visit-id"
            value={idSeen}
            onValueChange={setIdSeen}
            maxLength={GATE_LIMITS.idSeenMax}
            placeholder="Driving licence, Aadhaar…"
          />
          <Text color="tertiary">Say what it was, never write its number.</Text>
        </Field.Root>
      </div>
    </FormPanel>
  );
}
