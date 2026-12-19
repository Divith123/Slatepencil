import {
  FORM_KINDS,
  FORM_LIMITS,
  asksConsent,
  describeRetention,
  type FormInput,
  type FormKind,
} from "@/lib/domain/forms";
import {
  Checkbox,
  DatePicker,
  DetailSection,
  Field,
  Input,
  NumberStepper,
  SegmentedControl,
  SettingsRow,
  Text,
  Textarea,
} from "@repo/ui";

import { ClassChecklist } from "@/routes/_components/forms/fields/class-checklist";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";

const KINDS = FORM_KINDS.map((one) => ({ value: one.id, label: one.label }));
const AUDIENCE = [
  { value: "all", label: "Everyone" },
  { value: "chosen", label: "Chosen groups" },
] as const;

/**
 * What a form is for and who it goes to: its name, why it collects, what a respondent agrees to,
 * how long answers are kept, when it stops, who it is for and who may read the answers.
 * `sent` holds what cannot change once a form has gone out.
 */
export function SettingsSheet({
  draft,
  sent,
  classes,
  members,
  onChange,
}: {
  draft: FormInput;
  sent: boolean;
  classes: readonly SchoolClass[];
  members: readonly Member[];
  onChange: (patch: Partial<FormInput>) => void;
}) {
  const terms = useTerms();
  const say = usePhrase();
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const consents = asksConsent(draft);
  const picked = new Set(draft.classIds);
  const reviewers = new Set(draft.reviewerIds);
  const toggleReviewer = (id: string) =>
    onChange({
      reviewerIds: reviewers.has(id)
        ? draft.reviewerIds.filter((one) => one !== id)
        : [...draft.reviewerIds, id],
    });

  return (
    <>
      <Field.Root>
        <Field.Label htmlFor="form-name">Name</Field.Label>
        <Input
          id="form-name"
          value={draft.name}
          maxLength={FORM_LIMITS.name}
          autoComplete="off"
          onValueChange={(name) => onChange({ name })}
        />
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor="form-kind">Kind</Field.Label>
        <OptionSelect
          id="form-kind"
          value={draft.kind}
          options={KINDS}
          disabled={sent}
          onChange={(next) => next && onChange({ kind: next as FormKind })}
        />
        {sent ? (
          <Field.Description>
            A form that has gone out cannot become another kind.
          </Field.Description>
        ) : null}
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor="form-description">Description</Field.Label>
        <Textarea
          id="form-description"
          resize="auto"
          maxRows={6}
          maxLength={FORM_LIMITS.description}
          placeholder="What whoever opens it sees first"
          value={draft.description}
          onValueChange={(description) => onChange({ description })}
        />
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor="form-purpose">What the answers are collected for</Field.Label>
        <Textarea
          id="form-purpose"
          resize="auto"
          maxRows={6}
          maxLength={FORM_LIMITS.purpose}
          placeholder="e.g. To plan the trip and order what it needs"
          value={draft.purpose}
          onValueChange={(purpose) => onChange({ purpose })}
        />
        <Field.Description>
          Shown to whoever answers. Collect only what this needs.
        </Field.Description>
      </Field.Root>
      <Field.Root>
        <Field.Label htmlFor="form-consent">What a respondent agrees to</Field.Label>
        <Textarea
          id="form-consent"
          resize="auto"
          maxRows={8}
          maxLength={FORM_LIMITS.consentText}
          placeholder={
            draft.kind === "consent"
              ? "The permission being asked for, in plain words"
              : "Needed when a question is sensitive; leave empty otherwise"
          }
          value={draft.consentText}
          onValueChange={(consentText) => onChange({ consentText })}
        />
        <Field.Description>
          {consents
            ? "Whoever answers must agree to this first. If the words change, everyone is asked again."
            : "With nothing here, no agreement is asked for."}
        </Field.Description>
      </Field.Root>

      <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_5"}>
        <Field.Root>
          <Field.Label htmlFor="form-retention">Keep answers for (days)</Field.Label>
          <NumberStepper
            id="form-retention"
            min={1}
            max={FORM_LIMITS.retentionMax}
            step={1}
            value={draft.retentionDays}
            onValueChange={(next) =>
              onChange({ retentionDays: Math.round(next ?? FORM_LIMITS.retentionDefault) })
            }
          />
          <Field.Description>
            {`They are erased ${describeRetention(draft.retentionDays)} after they were last given.`}
          </Field.Description>
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="form-closes">Takes answers until</Field.Label>
          <DatePicker
            id="form-closes"
            dateFormat={dateOrder}
            weekStartsOn={1}
            placeholder={datePlaceholder}
            value={draft.closesOn}
            onChange={(closesOn) => onChange({ closesOn })}
          />
          <Field.Description>Leave empty to take answers until you close it.</Field.Description>
        </Field.Root>
      </div>

      <div>
        <SettingsRow
          checked={draft.anonymous}
          disabled={sent || draft.kind === "consent"}
          description={
            draft.kind === "consent"
              ? "A consent form has to say who agreed."
              : sent
                ? "Fixed once a form has gone out."
                : say(
                    "Answers are kept with no link to the {person} or to who answered. You still see who has answered, not what.",
                  )
          }
          onCheckedChange={(anonymous) =>
            onChange({ anonymous, allowChange: anonymous ? false : draft.allowChange })
          }
        >
          Anonymous
        </SettingsRow>
        <SettingsRow
          checked={draft.allowChange && !draft.anonymous}
          disabled={draft.anonymous || consents}
          description={
            consents
              ? "Anyone can change or take back what they agreed to."
              : draft.anonymous
                ? "An anonymous answer cannot be found again to change it."
                : "Whoever answered can change it while the form takes answers."
          }
          onCheckedChange={(allowChange) => onChange({ allowChange })}
        >
          Answers can be changed
        </SettingsRow>
      </div>

      <DetailSection title={say("Who it goes to")}>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
          <div className={"slatepencil-px_3"}>
            <SegmentedControl
              aria-label="Who the form goes to"
              value={draft.allClasses ? "all" : "chosen"}
              options={AUDIENCE.map((one) => ({
                value: one.value,
                label: one.value === "all" ? "Everyone" : `Chosen ${lower(terms.group.many)}`,
              }))}
              onValueChange={(next) => onChange({ allClasses: next === "all" })}
            />
          </div>
          <div className={"slatepencil-px_3"}>
            <Text color="tertiary">
              {draft.allClasses
                ? say("It goes to the {guardian.many} of every {person} at the {institution} now.")
                : say("It goes to the {guardian.many} of the {person.many} in the groups ticked.")}
            </Text>
          </div>
          {draft.allClasses ? null : (
            <ClassChecklist
              classes={classes}
              picked={picked}
              onChange={(next) => onChange({ classIds: [...next] })}
            />
          )}
        </div>
      </DetailSection>

      <DetailSection title="Who else can read the answers">
        <div className={"slatepencil-px_3 slatepencil-pb_1"}>
          <Text color="tertiary">
            You can, and so can anyone who may delete forms. Name others only if they need to.
          </Text>
        </div>
        {members.map((member) => (
          <div key={member.id} className={"slatepencil-px_3 slatepencil-py_1"}>
            <Checkbox
              variant="soft"
              className={"slatepencil-w_100%"}
              checked={reviewers.has(member.id)}
              onCheckedChange={() => toggleReviewer(member.id)}
            >
              <Text render={<span />}>{member.name}</Text>
            </Checkbox>
          </div>
        ))}
      </DetailSection>
    </>
  );
}
