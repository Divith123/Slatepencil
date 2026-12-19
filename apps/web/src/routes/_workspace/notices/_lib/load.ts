import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE } from "./notices-api";
import type { Notice } from "./types";

/** The first page of notices, pinned and newest first, as the list opens. */
export const loadNotices = () =>
  readFromApi<{ notices: Notice[]; total: number }>(
    `/v1/notices?limit=${PAGE_SIZE}`,
    (payload) => ({
      notices: (payload.notices as Notice[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { notices: [], total: 0 },
  );
