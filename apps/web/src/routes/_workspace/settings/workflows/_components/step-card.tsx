import { parseMoney, toInputValue } from "@/lib/domain/money";
import { WORKFLOW_LIMITS, type StepInput } from "@/lib/domain/workflows";
import { Card, Checkbox, Field, Input, Text } from "@repo/ui";

import { ItemHeader } from "@/routes/_components/forms/frames/item-header";
import { toggled } from "../_lib/draft";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";
import type { Member, Role } from "@/lib/directory/members";

/**
 * One step of a flow: what it is called, who may approve it (by role or by name), and, for a flow
 * that asks for an amount, the amount from which the step applies.
 */
export function StepCard({
  step,
  number,
  last,
  askAmount,
  roles,
  members,
  currency,
  onChange,
  onMove,
  onRemove,
}: {
  step: StepInput;
  number: number;
  last: boolean;
  askAmount: boolean;
  roles: readonly Role[];
  members: readonly Member[];
  currency: string;
  onChange: (patch: Partial<StepInput>) => void;
  onMove: (by: -1 | 1) => void;
  onRemove: () => void;
}) {
  const at = `Step ${number}`;
  return (
    <Card.Root width="full">
      <Card.Content>
        <section
          aria-label={at}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
        >
          <ItemHeader noun="step" number={number} last={last} onMove={onMove} onRemove={onRemove} />

          <Field.Root>
            <Field.Label htmlFor={`step-${number}-name`}>What this step is called</Field.Label>
            <Input
              id={`step-${number}-name`}
              value={step.name}
              maxLength={WORKFLOW_LIMITS.stepName}
              autoComplete="off"
              placeholder="e.g. Head of department"
              onValueChange={(name) => onChange({ name })}
            />
          </Field.Root>

          {askAmount && number > 1 ? (
            <Field.Root>
              <Field.Label htmlFor={`step-${number}-from`}>Applies to requests from</Field.Label>
              <MoneyInput
                id={`step-${number}-from`}
                label={`${at} applies from`}
                currency={currency}
                value={toInputValue(step.appliesFromAmount, currency)}
                onValueChange={(text) =>
                  onChange({ appliesFromAmount: parseMoney(text, currency) ?? Number.NaN })
                }
              />
              <Field.Description>
                A request for less than this skips the step. Leave it at nothing to include every
                request.
              </Field.Description>
            </Field.Root>
          ) : null}

          <fieldset
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"
            }
          >
            <Text render={<legend />} weight="medium">
              Anyone with this role may approve
            </Text>
            {roles.map((role) => (
              <Checkbox
                key={role.id}
                variant="soft"
                checked={step.roles.includes(role.id)}
                onCheckedChange={() => onChange({ roles: toggled(step.roles, role.id) })}
              >
                {role.label}
              </Checkbox>
            ))}
          </fieldset>

          <fieldset
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"
            }
          >
            <Text render={<legend />} weight="medium">
              And these people
            </Text>
            {members.map((member) => (
              <Checkbox
                key={member.id}
                variant="soft"
                checked={step.memberIds.includes(member.id)}
                onCheckedChange={() => onChange({ memberIds: toggled(step.memberIds, member.id) })}
              >
                {`${member.name}, ${member.roleLabel}`}
              </Checkbox>
            ))}
          </fieldset>
          <Text color="tertiary">
            Whoever asked never approves their own request, and nobody approves two steps of the
            same one.
          </Text>
        </section>
      </Card.Content>
    </Card.Root>
  );
}
