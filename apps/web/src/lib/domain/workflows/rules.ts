import {
  WORKFLOW_LIMITS,
  type FlowInput,
  type Route,
  type RouteStep,
  type StepInput,
} from "./workflows.js";

const unique = (values: readonly string[]): boolean => new Set(values).size === values.length;

/** What is wrong with a flow, in words; empty when it may be saved. */
export function flowProblems(input: FlowInput): string[] {
  const problems: string[] = [];
  const name = input.name.trim();
  if (name === "") problems.push("Give the flow a name.");
  if (name.length > WORKFLOW_LIMITS.name)
    problems.push(`Keep the name under ${WORKFLOW_LIMITS.name} characters.`);
  if (input.description.length > WORKFLOW_LIMITS.description)
    problems.push(`Keep the description under ${WORKFLOW_LIMITS.description} characters.`);

  if (input.steps.length === 0) problems.push("Add at least one step.");
  if (input.steps.length > WORKFLOW_LIMITS.steps)
    problems.push(`A flow has at most ${WORKFLOW_LIMITS.steps} steps.`);
  input.steps.forEach((step, index) => {
    const at = `Step ${index + 1}`;
    if (step.name.trim() === "") problems.push(`${at} needs a name.`);
    if (step.name.trim().length > WORKFLOW_LIMITS.stepName)
      problems.push(`${at}: keep the name under ${WORKFLOW_LIMITS.stepName} characters.`);
    if (step.roles.length + step.memberIds.length === 0)
      problems.push(`${at} needs someone to approve it.`);
    if (step.roles.length + step.memberIds.length > WORKFLOW_LIMITS.approvers)
      problems.push(`${at}: name at most ${WORKFLOW_LIMITS.approvers} approvers.`);
    if (!unique(step.roles) || !unique(step.memberIds))
      problems.push(`${at} names the same approver twice.`);
    if (!Number.isInteger(step.appliesFromAmount) || step.appliesFromAmount < 0)
      problems.push(`${at}: the amount it starts from cannot be negative.`);
    if (index === 0 && step.appliesFromAmount !== 0)
      problems.push("The first step has to apply to every request.");
  });

  const hours = input.escalateAfterHours;
  if (hours !== null) {
    if (!Number.isInteger(hours) || hours < 1 || hours > WORKFLOW_LIMITS.escalateAfterMax)
      problems.push(`Escalate after between 1 and ${WORKFLOW_LIMITS.escalateAfterMax} hours.`);
    if (input.escalateRole === null && input.escalateMemberId === null)
      problems.push("Say who a waiting step is escalated to.");
  }
  if (input.escalateRole !== null && input.escalateMemberId !== null)
    problems.push("Escalate to a role or to a person, not both.");
  if (!input.askAmount && input.steps.some((step) => step.appliesFromAmount > 0))
    problems.push("A step cannot depend on an amount when the flow does not ask for one.");
  return problems;
}

/**
 * The steps a request of this amount goes through, with their place in the flow. A flow that does
 * not ask for an amount sends every request through every step.
 */
export function routeOf(
  steps: readonly StepInput[],
  amount: number | null,
): { place: number; step: StepInput }[] {
  const worth = amount ?? 0;
  return steps
    .map((step, index) => ({ place: index + 1, step }))
    .filter(({ step }) => worth >= step.appliesFromAmount);
}

/** The flow as it is when a case starts on it, cut down to the steps that apply. */
export function routeFor(flow: FlowInput & { id: string | null }, amount: number | null): Route {
  return {
    flowId: flow.id,
    name: flow.name,
    askAmount: flow.askAmount,
    escalateAfterHours: flow.escalateAfterHours,
    escalateRole: flow.escalateRole,
    escalateMemberId: flow.escalateMemberId,
    steps: routeOf(flow.steps, flow.askAmount ? amount : null).map(({ step }): RouteStep => ({
      name: step.name,
      roles: [...step.roles],
      memberIds: [...step.memberIds],
    })),
  };
}

/** What is wrong with a request to start a case, in words; empty when it may be made. */
export function caseProblems(
  input: { title: string; details: string; amount: number | null },
  askAmount: boolean,
): string[] {
  const problems: string[] = [];
  const title = input.title.trim();
  if (title === "") problems.push("Say what you are asking approval for.");
  if (title.length > WORKFLOW_LIMITS.title)
    problems.push(`Keep the title under ${WORKFLOW_LIMITS.title} characters.`);
  if (input.details.length > WORKFLOW_LIMITS.details)
    problems.push(`Keep the details under ${WORKFLOW_LIMITS.details} characters.`);
  if (askAmount && (input.amount === null || !Number.isInteger(input.amount) || input.amount <= 0))
    problems.push("Enter the amount.");
  if (!askAmount && input.amount !== null) problems.push("This flow does not take an amount.");
  return problems;
}

export interface Decider {
  memberId: string;
  role: string;
}

/**
 * Whether a member may decide the step a case is at. The person who made the request never may,
 * nor anyone who approved an earlier step of it. Beyond those the step names, a case that was
 * escalated can be decided by whoever it was escalated to, and a step can be handed to a person.
 */
export function mayDecideStep(input: {
  member: Decider;
  step: RouteStep;
  route: Pick<Route, "escalateRole" | "escalateMemberId">;
  /** How many times this step has been escalated. */
  escalations: number;
  /** People this step was handed to. */
  handedTo: readonly string[];
  requesterId: string | null;
  /** Members who approved an earlier step of the same case. */
  earlierApprovers: readonly string[];
}): boolean {
  const { member, step, route } = input;
  if (member.memberId === input.requesterId) return false;
  if (input.earlierApprovers.includes(member.memberId)) return false;
  const named =
    step.roles.includes(member.role) ||
    step.memberIds.includes(member.memberId) ||
    input.handedTo.includes(member.memberId);
  const escalatedTo =
    input.escalations > 0 &&
    (route.escalateRole === member.role || route.escalateMemberId === member.memberId);
  return named || escalatedTo;
}
