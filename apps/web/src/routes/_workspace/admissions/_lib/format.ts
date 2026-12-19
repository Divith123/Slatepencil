import type { ApplicantSource, ApplicantStage, PaperStatus } from "./types";

/** The stages along the road, in order; the ones that end an application come last. */
export const STAGES: readonly ApplicantStage[] = [
  "enquiry",
  "applied",
  "offered",
  "accepted",
  "enrolled",
  "declined",
  "withdrawn",
];

export const STAGE_LABELS: Record<ApplicantStage, string> = {
  enquiry: "Enquiry",
  applied: "Applied",
  offered: "Offered",
  accepted: "Accepted",
  enrolled: "Enrolled",
  declined: "Declined",
  withdrawn: "Withdrawn",
};

export const STAGE_COLORS: Record<ApplicantStage, "gray" | "pink" | "amber" | "green" | "red"> = {
  enquiry: "gray",
  applied: "pink",
  offered: "amber",
  accepted: "amber",
  enrolled: "green",
  declined: "red",
  withdrawn: "gray",
};

/** What moving to a stage is called on the button that does it, when it carries on down the road. */
export const MOVE_LABELS: Record<ApplicantStage, string> = {
  enquiry: "Back to enquiry",
  applied: "Mark as applied",
  offered: "Make an offer",
  accepted: "Mark as accepted",
  enrolled: "Enrol",
  declined: "Decline",
  withdrawn: "Withdrawn by the family",
};

const ORDER: readonly ApplicantStage[] = ["enquiry", "applied", "offered", "accepted"];

/** Whether a move goes back along the road: to an earlier step, as when a mistake is undone. */
export function isStepBack(from: ApplicantStage, to: ApplicantStage): boolean {
  const here = ORDER.indexOf(from);
  const there = ORDER.indexOf(to);
  return here !== -1 && there !== -1 && there < here;
}

/**
 * The button for moving from one stage to another. A step back says what it undoes, so no one takes
 * "Mark as applied" on an offered application for a step forward; reopening an ended application
 * says so.
 */
export function moveLabel(from: ApplicantStage, to: ApplicantStage): string {
  if (isStepBack(from, to)) {
    return from === "offered" || from === "accepted"
      ? "Take the offer back"
      : `Back to ${STAGE_LABELS[to].toLowerCase()}`;
  }
  if ((from === "declined" || from === "withdrawn") && ORDER.includes(to))
    return "Reopen the application";
  return MOVE_LABELS[to];
}

export const SOURCES: readonly ApplicantSource[] = [
  "walk-in",
  "phone",
  "website",
  "referral",
  "campaign",
  "other",
];

export const SOURCE_LABELS: Record<ApplicantSource, string> = {
  "walk-in": "Walk-in",
  phone: "Phone call",
  website: "Website",
  referral: "Referral",
  campaign: "Campaign",
  other: "Other",
};

export const PAPER_LABELS: Record<PaperStatus, string> = {
  required: "Needed",
  received: "Received",
  verified: "Checked",
};

/** The stages that end an application, where a reason is asked for. */
export const ENDING: readonly ApplicantStage[] = ["declined", "withdrawn"];
