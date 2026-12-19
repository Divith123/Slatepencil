/**
 * Workflows and approvals (master spec M44): processes an institution defines for things that need
 * a sign-off, run as cases that move through one to three approval steps. A case keeps the route
 * it started on, every move is recorded with who made it, nobody approves their own case, and a
 * step that waits too long is escalated a bounded number of times. The rules here are shared by the
 * API, which enforces them, and the screens, which say what is wrong before a request is sent.
 */

export type CaseState = "pending" | "approved" | "rejected" | "cancelled";

export type CaseEventKind =
  | "started"
  | "approved"
  | "rejected"
  | "escalated"
  | "stalled"
  | "reassigned"
  | "retried"
  | "cancelled";

export const WORKFLOW_LIMITS = {
  name: 80,
  description: 500,
  steps: 3,
  stepName: 80,
  approvers: 20,
  title: 120,
  details: 2000,
  note: 500,
  /** Hours a step may wait before it is escalated, at the most. */
  escalateAfterMax: 720,
  /** How many times one step is escalated before it is left for an administrator. */
  escalations: 2,
} as const;

export interface StepInput {
  name: string;
  /** Role ids whose holders may approve this step. */
  roles: string[];
  /** Members who may approve it besides. */
  memberIds: string[];
  /** The step applies only to a request of at least this much, in minor units; 0 for all. */
  appliesFromAmount: number;
}

/** A flow as it is written. The rules that make it fit to save are `flowProblems`. */
export interface FlowInput {
  name: string;
  description: string;
  /** Whether a request names an amount, which decides which steps apply. */
  askAmount: boolean;
  /** Hours before a waiting step is escalated; null never escalates. */
  escalateAfterHours: number | null;
  escalateRole: string | null;
  escalateMemberId: string | null;
  steps: StepInput[];
}

export interface FlowDto extends FlowInput {
  id: string;
  active: boolean;
  /** Requests started on it, running or done. */
  cases: number;
  /** Requests running now. */
  pending: number;
  createdByName: string;
  updatedAt: string;
}

/** What a flow looked like when a case started on it. It never changes, so a running case keeps its route. */
export interface RouteStep {
  name: string;
  roles: string[];
  memberIds: string[];
}

export interface Route {
  flowId: string | null;
  name: string;
  askAmount: boolean;
  escalateAfterHours: number | null;
  escalateRole: string | null;
  escalateMemberId: string | null;
  steps: RouteStep[];
}

interface PersonRef {
  id: string;
  name: string;
}

interface CaseEventDto {
  id: string;
  kind: CaseEventKind;
  /** The step in the route this concerned, from 1; null for the case as a whole. */
  step: number | null;
  stepName: string;
  actorName: string;
  note: string;
  at: string;
}

export interface CaseDto {
  id: string;
  flowName: string;
  title: string;
  details: string;
  amount: number | null;
  state: CaseState;
  requestedBy: PersonRef;
  /** The step it is at, from 1, out of `stepCount`. */
  step: number;
  stepCount: number;
  stepName: string;
  /** Who may decide the step it is at, and how many times it has been escalated. */
  approvers: PersonRef[];
  escalations: number;
  /** It was escalated as far as it goes and nobody has acted. */
  stalled: boolean;
  startedAt: string;
  stepStartedAt: string;
  decidedAt: string | null;
  /** What the viewer may do with it. */
  can: { decide: boolean; cancel: boolean; reassign: boolean; retry: boolean };
}

export interface CaseDetailDto extends CaseDto {
  route: Route;
  events: CaseEventDto[];
}

export interface CaseCountsDto {
  pending: number;
  stalled: number;
  approved: number;
  rejected: number;
}

export interface CaseListDto {
  cases: CaseDto[];
  total: number;
  counts: CaseCountsDto;
}

interface SimulatedStep {
  /** The step's place in the flow, from 1. */
  step: number;
  name: string;
  approvers: PersonRef[];
}

export interface SimulationDto {
  steps: SimulatedStep[];
  /** What would stop a request, in words; empty when it would run. */
  problems: string[];
  /** Hours after which each step would be escalated, and to whom. */
  escalation: { afterHours: number; to: PersonRef[]; limit: number } | null;
}

export const CASE_STATE_LABEL: Record<CaseState, string> = {
  pending: "Waiting for approval",
  approved: "Approved",
  rejected: "Rejected",
  cancelled: "Cancelled",
};

export const EVENT_LABEL: Record<CaseEventKind, string> = {
  started: "Started",
  approved: "Approved",
  rejected: "Rejected",
  escalated: "Escalated",
  stalled: "Left for an administrator",
  reassigned: "Handed to another approver",
  retried: "Started again",
  cancelled: "Cancelled",
};

/** What a person who may start a request sees of a flow that is switched on: its name and the steps, not who approves them. */
export interface StartableFlowDto {
  id: string;
  name: string;
  description: string;
  askAmount: boolean;
  stepNames: string[];
}
