import type { AwardStatus, SchemeStatus } from "@/lib/domain/scholarships";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

export const AWARD_STATUS: Record<AwardStatus, { label: string; color: TagColor }> = {
  pending: { label: "Waiting for a decision", color: "amber" },
  approved: { label: "In force", color: "green" },
  rejected: { label: "Declined", color: "red" },
  revoked: { label: "Taken back", color: "gray" },
};

export const SCHEME_STATUS: Record<SchemeStatus, { label: string; color: TagColor }> = {
  open: { label: "Taking applications", color: "green" },
  closed: { label: "Closed", color: "gray" },
};
