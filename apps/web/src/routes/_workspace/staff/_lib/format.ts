import type { Terms } from "@/lib/institution/terms";
import type { StaffCategory, StaffStatus } from "./types";

export const CATEGORIES: StaffCategory[] = ["teaching", "administrative", "support"];
export const STATUSES: StaffStatus[] = ["active", "on-leave", "left"];

/** How each type of work reads. Teaching staff go by the institution's own word: teacher, lecturer, trainer. */
export function categoryLabel(category: StaffCategory, terms: Terms): string {
  if (category === "teaching") return terms.staff.one;
  return category === "administrative" ? "Office staff" : "Support staff";
}

export const STATUS_LABELS: Record<StaffStatus, string> = {
  active: "Active",
  "on-leave": "On leave",
  left: "Left",
};

export const STATUS_COLORS: Record<StaffStatus, "green" | "amber" | "gray"> = {
  active: "green",
  "on-leave": "amber",
  left: "gray",
};

/** The role to offer first for a type of work. */
export const DEFAULT_ROLE: Record<StaffCategory, string> = {
  teaching: "teacher",
  administrative: "front-desk",
  support: "staff",
};
