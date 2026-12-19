import type { CaseListDto, FlowDto, FlowInput, SimulationDto } from "@/lib/domain/workflows";

import { apiArea } from "@/lib/api/client";
import { pageQuery } from "@/lib/lists/paged-list";

const send = apiArea("/v1/workflows", "Workflows could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const flow = async (response: Response): Promise<FlowDto> =>
  ((await response.json()) as { flow: FlowDto }).flow;

export const createFlow = async (input: Partial<FlowInput>): Promise<FlowDto> =>
  flow(await send("/flows", { method: "POST", body: json(input) }));

export const saveFlow = async (flowId: string, input: FlowInput): Promise<FlowDto> =>
  flow(await send(`/flows/${id(flowId)}`, { method: "PUT", body: json(input) }));

export const switchFlow = async (flowId: string, on: boolean): Promise<FlowDto> =>
  flow(await send(`/flows/${id(flowId)}/${on ? "activate" : "pause"}`, { method: "POST" }));

export async function removeFlow(flowId: string): Promise<void> {
  await send(`/flows/${id(flowId)}`, { method: "DELETE" });
}

/** Tries a flow as it is on screen, saved or not. Nothing is written. */
export async function tryFlow(input: {
  flowId: string;
  flow: FlowInput;
  amount: number | null;
  requesterId: string;
}): Promise<SimulationDto> {
  const response = await send(`/flows/${id(input.flowId)}/simulate`, {
    method: "POST",
    body: json({ flow: input.flow, amount: input.amount, requesterId: input.requesterId }),
  });
  return ((await response.json()) as { simulation: SimulationDto }).simulation;
}

export async function fetchCases(query: {
  state: string;
  stalled: string;
  q: string;
}): Promise<CaseListDto> {
  const response = await send(`/cases?${pageQuery(query, 100, 0)}`);
  return (await response.json()) as CaseListDto;
}
