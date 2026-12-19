import {
  WORKFLOW_LIMITS,
  type FlowDto,
  type FlowInput,
  type StepInput,
} from "@/lib/domain/workflows";

/** A flow as it is being written, before it is saved. */
export const draftOf = (flow: FlowDto): FlowInput => ({
  name: flow.name,
  description: flow.description,
  askAmount: flow.askAmount,
  escalateAfterHours: flow.escalateAfterHours,
  escalateRole: flow.escalateRole,
  escalateMemberId: flow.escalateMemberId,
  steps: flow.steps,
});

export const sameDraft = (a: FlowInput, b: FlowInput): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

const blankStep = (): StepInput => ({
  name: "",
  roles: [],
  memberIds: [],
  appliesFromAmount: 0,
});

export const addStep = (steps: readonly StepInput[]): StepInput[] =>
  steps.length >= WORKFLOW_LIMITS.steps ? [...steps] : [...steps, blankStep()];

export const changeStep = (
  steps: readonly StepInput[],
  at: number,
  patch: Partial<StepInput>,
): StepInput[] => steps.map((one, index) => (index === at ? { ...one, ...patch } : one));

export const removeStep = (steps: readonly StepInput[], at: number): StepInput[] =>
  steps.filter((_, index) => index !== at);

/** Moves a step up (`-1`) or down (`1`); the first step always applies to every request, so it takes that with it. */
export function moveStep(steps: readonly StepInput[], at: number, by: -1 | 1): StepInput[] {
  const to = at + by;
  if (at < 0 || to < 0 || to >= steps.length) return [...steps];
  const next = [...steps];
  const [moved] = next.splice(at, 1);
  next.splice(to, 0, moved!);
  const [head, ...rest] = next;
  return head ? [{ ...head, appliesFromAmount: 0 }, ...rest] : next;
}

/** Adds a role or person to a list, or takes it off, keeping each once. */
export const toggled = (list: readonly string[], value: string): string[] =>
  list.includes(value) ? list.filter((one) => one !== value) : [...list, value];
