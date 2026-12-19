import type { NoticeAudience, NoticeDto, NoticeStatus } from "@/lib/domain/notices";

export type { NoticeAudience, NoticeStatus };
export type Notice = NoticeDto;

export const AUDIENCE_COLORS: Record<NoticeAudience, "pink" | "green" | "gray"> = {
  all: "pink",
  guardians: "green",
  staff: "gray",
};

export const AUDIENCES: NoticeAudience[] = ["all", "guardians", "staff"];

export const STATUS_LABELS: Record<NoticeStatus, string> = {
  draft: "Draft",
  published: "Published",
  expired: "Expired",
};

export const STATUS_COLORS: Record<NoticeStatus, "gray" | "green" | "amber"> = {
  draft: "gray",
  published: "green",
  expired: "amber",
};

export type NoticeSort = "newest" | "oldest";
