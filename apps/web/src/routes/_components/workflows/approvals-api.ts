import type { CaseDetailDto } from "@/lib/domain/workflows";

import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/approvals", "Approvals could not be reached.");
const admin = apiArea("/v1/workflows", "Workflows could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const one = async (response: Response): Promise<CaseDetailDto> =>
  ((await response.json()) as { case: CaseDetailDto }).case;

export async function startApproval(input: {
  flowId: string;
  title: string;
  details: string;
  amount: number | null;
}): Promise<CaseDetailDto> {
  return one(await send("", { method: "POST", body: json(input) }));
}

export async function decideApproval(
  caseId: string,
  input: { decision: "approve" | "reject"; note: string; step: number },
): Promise<CaseDetailDto> {
  return one(await send(`/${id(caseId)}/decision`, { method: "POST", body: json(input) }));
}

export async function cancelApproval(caseId: string, note: string): Promise<CaseDetailDto> {
  return one(await send(`/${id(caseId)}/cancel`, { method: "POST", body: json({ note }) }));
}

export async function handOver(
  caseId: string,
  input: { memberId: string; note: string },
): Promise<CaseDetailDto> {
  return one(await admin(`/cases/${id(caseId)}/reassign`, { method: "POST", body: json(input) }));
}

export async function startOver(caseId: string, note: string): Promise<CaseDetailDto> {
  return one(await admin(`/cases/${id(caseId)}/retry`, { method: "POST", body: json({ note }) }));
}
