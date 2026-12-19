import type { NoticeReachDto } from "@/lib/domain/notices";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { Notice, NoticeAudience, NoticeSort, NoticeStatus } from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;

const send = apiArea("/v1/notices", FALLBACK);

const readNotice = async (response: Response): Promise<Notice> =>
  ((await response.json()) as { notice: Notice }).notice;

export interface NoticeQuery {
  q: string;
  status: NoticeStatus | "";
  audience: NoticeAudience | "";
  sort: NoticeSort;
}

export async function fetchNotices(
  query: NoticeQuery,
  offset: number,
  signal?: AbortSignal,
  limit: number = PAGE_SIZE,
): Promise<Page<Notice>> {
  const { q, status, audience, sort } = query;
  const response = await send(`?${pageQuery({ q, status, audience, sort }, limit, offset)}`, {
    signal,
  });
  const page = (await response.json()) as { notices: Notice[]; total: number };
  return { items: page.notices, total: page.total };
}

export interface NoticeInput {
  title?: string;
  body?: string;
  audience?: NoticeAudience;
  pinned?: boolean;
  expiresOn?: string | null;
  /** The classes it is for; empty for every class. */
  classIds?: string[];
  /** Every reader is asked to confirm they have read it. */
  requireAcknowledgement?: boolean;
}

export async function createNotice(input: NoticeInput, publish: boolean): Promise<Notice> {
  return readNotice(
    await send("", { method: "POST", body: JSON.stringify({ ...input, publish }) }),
  );
}

export async function updateNotice(id: string, changes: NoticeInput): Promise<Notice> {
  return readNotice(
    await send(`/${encodeURIComponent(id)}`, { method: "PATCH", body: JSON.stringify(changes) }),
  );
}

export async function setPublished(id: string, published: boolean): Promise<Notice> {
  return readNotice(
    await send(`/${encodeURIComponent(id)}/${published ? "publish" : "unpublish"}`, {
      method: "POST",
    }),
  );
}

export async function removeNotice(id: string): Promise<void> {
  await send(`/${encodeURIComponent(id)}`, { method: "DELETE" });
}

const idOf = encodeURIComponent;

/** Notes that the caller opened a notice addressed to the team. */
export async function markNoticeRead(id: string): Promise<void> {
  await send(`/${idOf(id)}/read`, { method: "POST" });
}

/** Confirms a notice addressed to the team that asks to be confirmed. */
export async function confirmNotice(id: string): Promise<Notice> {
  return readNotice(await send(`/${idOf(id)}/acknowledge`, { method: "POST" }));
}

export async function fetchReach(
  id: string,
  query: { state: string; q: string },
  signal?: AbortSignal,
): Promise<NoticeReachDto> {
  const response = await send(`/${idOf(id)}/reach?${pageQuery(query, 100, 0)}`, { signal });
  return (await response.json()) as NoticeReachDto;
}

export async function remindAbout(id: string): Promise<{ sent: number; failed: number }> {
  return (await (await send(`/${idOf(id)}/remind`, { method: "POST" })).json()) as {
    sent: number;
    failed: number;
  };
}
