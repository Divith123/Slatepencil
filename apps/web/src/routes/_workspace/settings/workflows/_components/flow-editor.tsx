import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import { flowProblems, WORKFLOW_LIMITS, type FlowDto } from "@/lib/domain/workflows";
import {
  Button,
  Checkbox,
  Field,
  IconPlus,
  Input,
  NumberStepper,
  SegmentedControl,
  Section,
  Tag,
  Text,
  Textarea,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { usePageTitle } from "@/lib/shell/page-title";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { SettingsPage } from "../../_components/settings-page";
import { addStep, changeStep, draftOf, moveStep, removeStep, sameDraft } from "../_lib/draft";
import { removeFlow, saveFlow, switchFlow } from "../_lib/workflows-api";
import { SimulatePanel } from "./simulate-panel";
import { StepCard } from "./step-card";
import type { Member, Role } from "@/lib/directory/members";

const TARGETS = [
  { value: "role", label: "A role" },
  { value: "person", label: "A person" },
] as const;

/**
 * One flow: what it is called, its steps, and when a waiting step is escalated, with a way to try
 * it as it stands before it is saved or switched on. Changing a flow never moves a request that is
 * already running; each keeps the route it started on.
 */
export function FlowEditor({
  initial,
  roles,
  members,
  me,
  currency,
}: {
  initial: FlowDto;
  roles: readonly Role[];
  members: readonly Member[];
  me: string;
  currency: string;
}) {
  const router = useRouter();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [flow, setFlow] = useState(initial);
  const [saved, setSaved] = useState(() => draftOf(initial));
  const [draft, setDraft] = useState(saved);
  const [removing, setRemoving] = useState(false);
  usePageTitle(flow.name);

  const dirty = !sameDraft(draft, saved);
  const problems = useMemo(() => flowProblems(draft), [draft]);
  const patch = (change: Partial<typeof draft>) =>
    setDraft((current) => ({ ...current, ...change }));
  const escalates = draft.escalateAfterHours !== null;
  const target = draft.escalateMemberId !== null ? "person" : "role";

  const adopt = (next: FlowDto) => {
    const fresh = draftOf(next);
    setFlow(next);
    setSaved(fresh);
    setDraft(fresh);
  };

  const save = () =>
    runBusy(async () => {
      try {
        adopt(await saveFlow(flow.id, draft));
      } catch (failure) {
        fail(failure);
      }
    });

  const toggle = () =>
    runBusy(async () => {
      try {
        setFlow(await switchFlow(flow.id, !flow.active));
      } catch (failure) {
        fail(failure);
      }
    });

  const remove = () =>
    runBusy(async () => {
      try {
        await removeFlow(flow.id);
        router.push("/settings/workflows");
      } catch (failure) {
        setRemoving(false);
        fail(failure);
      }
    });

  return (
    <SettingsPage
      title={flow.name}
      description="Who approves each step, and what happens when they take too long."
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <Tag color={flow.active ? "green" : "gray"} weight="medium">
          {flow.active ? "Switched on" : "Paused"}
        </Tag>
        <Text color="tertiary">
          {flow.cases === 0
            ? "No requests yet."
            : `${flow.cases} requests, ${flow.pending} waiting.`}
        </Text>
        <Button
          variant={flow.active ? "outline" : "solid"}
          color={flow.active ? undefined : "accent"}
          loading={busy}
          disabled={dirty}
          onClick={() => void toggle()}
        >
          {flow.active ? "Pause" : "Switch on"}
        </Button>
        {dirty ? <Text color="tertiary">Save your changes first.</Text> : null}
        <Button variant="ghost" color="danger" disabled={busy} onClick={() => setRemoving(true)}>
          Delete flow
        </Button>
      </div>

      <Section.Root>
        <Section.Header title="The process" />
        <Field.Root>
          <Field.Label htmlFor="flow-name">Name</Field.Label>
          <Input
            id="flow-name"
            value={draft.name}
            maxLength={WORKFLOW_LIMITS.name}
            autoComplete="off"
            onValueChange={(name) => patch({ name })}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="flow-description">What it is for</Field.Label>
          <Textarea
            id="flow-description"
            resize="auto"
            maxRows={6}
            maxLength={WORKFLOW_LIMITS.description}
            value={draft.description}
            onValueChange={(description) => patch({ description })}
          />
        </Field.Root>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Checkbox
            variant="soft"
            checked={draft.askAmount}
            onCheckedChange={(askAmount) =>
              patch({
                askAmount,
                steps: askAmount
                  ? draft.steps
                  : draft.steps.map((one) => ({ ...one, appliesFromAmount: 0 })),
              })
            }
          >
            Asks for an amount
          </Checkbox>
          <Text color="tertiary">
            Whoever asks gives an amount, and a step can apply only above one.
          </Text>
        </div>
      </Section.Root>

      <Section.Root>
        <Section.Header
          title="Steps"
          description="Each step needs one approval, in order. Up to three."
          adornment={
            <Button
              variant="outline"
              disabled={draft.steps.length >= WORKFLOW_LIMITS.steps}
              startIcon={<IconPlus size="var(--t-icon-size-md)" />}
              onClick={() => patch({ steps: addStep(draft.steps) })}
            >
              Add a step
            </Button>
          }
        />
        {draft.steps.map((step, index) => (
          <StepCard
            key={index}
            step={step}
            number={index + 1}
            last={index === draft.steps.length - 1}
            askAmount={draft.askAmount}
            roles={roles}
            members={members}
            currency={currency}
            onChange={(change) => patch({ steps: changeStep(draft.steps, index, change) })}
            onMove={(by) => patch({ steps: moveStep(draft.steps, index, by) })}
            onRemove={() => patch({ steps: removeStep(draft.steps, index) })}
          />
        ))}
      </Section.Root>

      <Section.Root>
        <Section.Header
          title="When a step waits too long"
          description={`It is escalated up to ${WORKFLOW_LIMITS.escalations} times, then left for an administrator. Whoever asked is never the one it goes to.`}
        />
        <Checkbox
          variant="soft"
          checked={escalates}
          onCheckedChange={(on) =>
            patch(
              on
                ? { escalateAfterHours: 48, escalateRole: "admin", escalateMemberId: null }
                : { escalateAfterHours: null, escalateRole: null, escalateMemberId: null },
            )
          }
        >
          Escalate a step that is not decided
        </Checkbox>
        {escalates ? (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_flex-end slatepencil-gap_4"
            }
          >
            <Field.Root>
              <Field.Label htmlFor="flow-hours">After (hours)</Field.Label>
              <NumberStepper
                id="flow-hours"
                min={1}
                max={WORKFLOW_LIMITS.escalateAfterMax}
                step={1}
                value={draft.escalateAfterHours}
                onValueChange={(next) => patch({ escalateAfterHours: Math.round(next ?? 48) })}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label render={<span id="flow-target-label" />} nativeLabel={false}>
                It goes to
              </Field.Label>
              <SegmentedControl
                aria-labelledby="flow-target-label"
                value={target}
                options={TARGETS}
                onValueChange={(next) =>
                  patch(
                    next === "role"
                      ? { escalateRole: "admin", escalateMemberId: null }
                      : { escalateRole: null, escalateMemberId: members[0]?.id ?? null },
                  )
                }
              />
            </Field.Root>
            <div className={"slatepencil-w_240px"}>
              {target === "role" ? (
                <OptionSelect
                  label="Role it goes to"
                  value={draft.escalateRole}
                  options={roles.map((role) => ({ value: role.id, label: role.label }))}
                  onChange={(next) => patch({ escalateRole: next })}
                />
              ) : (
                <OptionSelect
                  label="Person it goes to"
                  value={draft.escalateMemberId}
                  options={members.map((one) => ({ value: one.id, label: one.name }))}
                  onChange={(next) => patch({ escalateMemberId: next })}
                />
              )}
            </div>
          </div>
        ) : null}
      </Section.Root>

      {problems.length > 0 ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Text weight="medium">Before it can be saved</Text>
          <ul className={"slatepencil-m_0 slatepencil-ps_5"}>
            {problems.map((problem) => (
              <li key={problem}>
                <Text color="secondary">{problem}</Text>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
      <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
        <Button
          variant="solid"
          color="accent"
          loading={busy}
          disabled={!dirty || problems.length > 0}
          onClick={() => void save()}
        >
          Save changes
        </Button>
        <Text color="secondary">{dirty ? "Changes not saved" : "Saved"}</Text>
      </div>

      <SimulatePanel flowId={flow.id} draft={draft} members={members} me={me} currency={currency} />

      <ConfirmDialog
        open={removing}
        title="Delete this flow?"
        body="Nobody has made a request on it, so nothing else is affected. If anyone has, it is kept and can be paused instead."
        confirmLabel="Delete"
        tone="danger"
        busy={busy}
        onCancel={() => setRemoving(false)}
        onConfirm={() => void remove()}
      />
    </SettingsPage>
  );
}
