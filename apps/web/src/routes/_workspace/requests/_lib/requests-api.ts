import type {
  RequestChannel,
  RequestCountsDto,
  RequestDetailDto,
  RequestDto,
  RequestPriority,
  RequestType,
} from "@/lib/domain/requests";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";

const send = apiArea("/v1/requests", "The requests could not be reached.");

export const PAGE_SIZE = 100;

export type Queue = "needs-me" | "all" | "mine";

export interface RequestQuery {
  q: string;
  type: string;
  status: string;
}

export interface RequestPayload {
  type: RequestType;
  subject: string;
  details: string;
  studentId?: string;
  fromDate?: string;
  toDate?: string;
  priority: RequestPriority;
  channel: RequestChannel;
}

/** The list for one queue; the queue is fixed by the page, the rest by the view bar. */
export const fetchQueue =
  (queue: Queue) =>
  async (query: RequestQuery, offset: number, signal: AbortSignal): Promise<Page<RequestDto>> => {
    const response = await send(`?${pageQuery({ ...query, queue }, PAGE_SIZE, offset)}`, {
      signal,
    });
    const page = (await response.json()) as { requests: RequestDto[]; total: number };
    return { items: page.requests, total: page.total };
  };

export async function fetchCounts(): Promise<RequestCountsDto> {
  return (await (await send("/counts")).json()) as RequestCountsDto;
}

export async function fetchRequest(id: string, signal?: AbortSignal): Promise<RequestDetailDto> {
  return ((await (await send(`/${id}`, { signal })).json()) as { request: RequestDetailDto })
    .request;
}

export async function fetchHandlers(): Promise<{ id: string; name: string }[]> {
  return ((await (await send("/handlers")).json()) as { handlers: { id: string; name: string }[] })
    .handlers;
}

export async function raiseRequest(payload: RequestPayload): Promise<RequestDto> {
  const response = await send("", { method: "POST", body: JSON.stringify(payload) });
  return ((await response.json()) as { request: RequestDto }).request;
}

async function act(id: string, path: string, method: string, body?: unknown) {
  const response = await send(`/${id}${path}`, {
    method,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  return ((await response.json()) as { request: RequestDetailDto }).request;
}

export const assignRequest = (id: string, memberId: string | null) =>
  act(id, "/assignee", "PATCH", { memberId });

export const decideRequest = (
  id: string,
  outcome: "approved" | "declined" | "resolved",
  note: string,
) => act(id, "/decision", "POST", { outcome, note });

export const reopenRequest = (id: string) => act(id, "/reopen", "POST");

export const escalateRequest = (id: string, reason: string) =>
  act(id, "/escalate", "POST", { reason });

export const withdrawRequest = (id: string) => act(id, "/withdraw", "POST");

export const commentOnRequest = (id: string, body: string, internal: boolean) =>
  act(id, "/comments", "POST", { body, internal });

export async function removeRequest(id: string): Promise<void> {
  await send(`/${id}`, { method: "DELETE" });
}
