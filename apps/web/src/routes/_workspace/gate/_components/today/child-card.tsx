import { useState } from "react";

import { Button, Callout, Checkbox, Field, Heading, Input, Radio, Tag, Text } from "@repo/ui";

import { GATE_LIMITS, type LookupDto, type ReleaseResultDto } from "@/lib/domain/gate";

import { useBusy } from "@/lib/ui/busy";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { handOver } from "../../_lib/gate-api";
import { clockOf } from "@/lib/time/stamps";

/** The value of the choice that means "someone who is not on the list". */
const SOMEONE_ELSE = "else";

/**
 * One child at the gate: who is out, who is on hold, and the choices for who is collecting them.
 * Only people who may collect them now can be picked; anyone else is typed in and will be held
 * for a supervisor, which the screen says before the officer presses the button. A person who is
 * barred is named and cannot be chosen.
 */
export function ChildCard({
  child,
  onResult,
}: {
  child: LookupDto;
  onResult: (result: ReleaseResultDto, child: LookupDto) => void;
}) {
  const terms = useTerms();
  const [choice, setChoice] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [relation, setRelation] = useState("");
  const [idChecked, setIdChecked] = useState(false);
  const [idNote, setIdNote] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const blocked = child.out !== null || child.holdOpen;
  const someoneElse = choice === SOMEONE_ELSE;
  const ready = choice !== null && (!someoneElse || name.trim() !== "") && idChecked;

  async function submit() {
    if (!ready || choice === null) return;
    await runBusy(async () => {
      setError(null);
      try {
        const result = await handOver({
          studentId: child.studentId,
          idChecked,
          idNote: idNote.trim() || undefined,
          ...(someoneElse
            ? { name: name.trim(), relation: relation.trim() || undefined }
            : { grantId: choice }),
        });
        onResult(result, child);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That could not be recorded.");
      }
    });
  }

  return (
    <section
      aria-label={child.name}
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-bdr_lg slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.medium slatepencil-p_4"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <Heading level={2} size="md" className={"slatepencil-flex_1 slatepencil-min-w_0px"}>
          {child.name}
        </Heading>
        <Text color="tertiary">
          {[child.admissionNumber, child.className].filter(Boolean).join(" · ")}
        </Text>
      </div>

      {child.out ? (
        <Callout
          variant="warning"
          width="full"
          title={`Already handed over to ${child.out.to} at ${clockOf(child.out.at)}`}
          description={`They are not at ${lower(terms.institution.one)}. Use Handovers to mark them back.`}
        />
      ) : null}
      {child.holdOpen ? (
        <Callout
          variant="warning"
          width="full"
          title="A release for them is waiting for a supervisor"
          description="Do not hand them over until it is decided."
        />
      ) : null}

      {child.barredNow.length > 0 ? (
        <Callout
          variant="error"
          width="full"
          title={`Not to be handed to: ${child.barredNow.join(", ")}`}
          description={`If ${child.barredNow.length === 1 ? "they come" : "any of them comes"} to collect ${lower(terms.person.one)}, do not hand over. Ask a supervisor.`}
        />
      ) : null}

      {!blocked ? (
        <form
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
          onSubmit={(event) => {
            event.preventDefault();
            void submit();
          }}
        >
          <Radio.Group
            aria-label={`Who is collecting ${child.name}`}
            value={choice ?? ""}
            onValueChange={(next) => setChoice(String(next))}
          >
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
              {child.authorisedNow.length === 0 ? (
                <Text color="tertiary">
                  Nobody is authorised to collect them now. Anyone who comes will be held for a
                  supervisor.
                </Text>
              ) : null}
              {child.authorisedNow.map((person) => (
                <Radio key={person.grantId} variant="card" value={person.grantId}>
                  <span
                    className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}
                  >
                    <span
                      className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}
                    >
                      <Text weight="medium" render={<span />}>
                        {person.name}
                      </Text>
                      {person.relation ? <Tag color="gray">{person.relation}</Tag> : null}
                      {person.untilTime ? (
                        <Text
                          color="tertiary"
                          render={<span />}
                        >{`until ${person.untilTime}`}</Text>
                      ) : null}
                    </span>
                    {person.idHint || person.phone ? (
                      <Text color="secondary" render={<span />}>
                        {[person.idHint && `Check: ${person.idHint}`, person.phone]
                          .filter(Boolean)
                          .join(" · ")}
                      </Text>
                    ) : null}
                  </span>
                </Radio>
              ))}
              <Radio variant="card" value={SOMEONE_ELSE}>
                Someone else
              </Radio>
            </div>
          </Radio.Group>

          {someoneElse ? (
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
              <Callout
                variant="warning"
                width="full"
                title="They are not on the list"
                description="This will be held for a supervisor. Do not hand them over."
              />
              <Field.Root>
                <Field.Label htmlFor={`name-${child.studentId}`}>Their name</Field.Label>
                <Input
                  id={`name-${child.studentId}`}
                  value={name}
                  onValueChange={setName}
                  maxLength={GATE_LIMITS.nameMax}
                />
              </Field.Root>
              <Field.Root>
                <Field.Label htmlFor={`relation-${child.studentId}`}>
                  Relation (optional)
                </Field.Label>
                <Input
                  id={`relation-${child.studentId}`}
                  value={relation}
                  onValueChange={setRelation}
                  maxLength={GATE_LIMITS.relationMax}
                />
              </Field.Root>
            </div>
          ) : null}

          <Checkbox size="md" variant="soft" checked={idChecked} onCheckedChange={setIdChecked}>
            I have checked who they are
          </Checkbox>
          <Field.Root>
            <Field.Label htmlFor={`idnote-${child.studentId}`}>
              What you checked (optional)
            </Field.Label>
            <Input
              id={`idnote-${child.studentId}`}
              value={idNote}
              onValueChange={setIdNote}
              maxLength={GATE_LIMITS.idSeenMax}
              placeholder="Aadhaar, driving licence…"
            />
          </Field.Root>

          {error ? (
            <Text color="danger" role="alert">
              {error}
            </Text>
          ) : null}
          <div>
            <Button type="submit" variant="solid" color="accent" loading={busy} disabled={!ready}>
              {someoneElse ? "Ask a supervisor" : "Hand over"}
            </Button>
          </div>
        </form>
      ) : null}
    </section>
  );
}
