import type { PortalRequestDto, RequestType } from "@/lib/domain/requests";

import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/portal/requests", "Your requests could not be reached.");

export interface PortalRequestPayload {
  type: RequestType;
  subject: string;
  details: string;
  studentId?: string;
  fromDate?: string;
  toDate?: string;
}

async function one(response: Response): Promise<PortalRequestDto> {
  return ((await response.json()) as { request: PortalRequestDto }).request;
}

export async function askSchool(payload: PortalRequestPayload): Promise<PortalRequestDto> {
  return one(await send("", { method: "POST", body: JSON.stringify(payload) }));
}

export async function replyOnRequest(id: string, body: string): Promise<PortalRequestDto> {
  return one(await send(`/${id}/comments`, { method: "POST", body: JSON.stringify({ body }) }));
}

export async function withdrawMyRequest(id: string): Promise<PortalRequestDto> {
  return one(await send(`/${id}/withdraw`, { method: "POST" }));
}
