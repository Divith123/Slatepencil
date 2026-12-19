import type { Gender, GuardianRelation } from "@/lib/directory/students";
/** Where an application stands. The server owns the rules for moving between these. */
export type ApplicantStage =
  "enquiry" | "applied" | "offered" | "accepted" | "enrolled" | "declined" | "withdrawn";

export type ApplicantSource = "walk-in" | "phone" | "website" | "referral" | "campaign" | "other";

export type PaperStatus = "required" | "received" | "verified";

interface Paper {
  id: string;
  name: string;
  status: PaperStatus;
}

export interface Applicant {
  id: string;
  firstName: string;
  lastName: string;
  gender: Gender | null;
  /** `YYYY-MM-DD`. */
  dateOfBirth: string | null;
  guardianName: string;
  guardianRelation: GuardianRelation;
  phone: string;
  email: string;
  address: string;
  classId: string | null;
  className: string | null;
  offerSectionId: string | null;
  offerSectionName: string | null;
  stage: ApplicantStage;
  source: ApplicantSource;
  /** The campaign or advert the enquiry came through, written by hand. */
  campaign: string;
  /** Who is chasing this enquiry, as a member's id, with the name kept for reading. */
  ownerId: string | null;
  ownerName: string;
  /** The day the family was first reached, `YYYY-MM-DD`, or null when they were not. */
  contactedOn: string | null;
  enquiredOn: string;
  appliedOn: string | null;
  offeredOn: string | null;
  closedReason: string;
  studentId: string | null;
  /** Where they could be moved now; the server decides, and the screen offers exactly these. */
  nextStages: ApplicantStage[];
  papers: { total: number; verified: number };
  /** The checklist; only a single applicant's reply carries it. */
  documents?: Paper[];
}

/** A family a new enquiry may already be on file for, found by the phone number or address typed. */
export interface LeadMatch {
  id: string;
  name: string;
  guardianName: string;
  stage: ApplicantStage;
  enquiredOn: string;
  className: string | null;
  phone: string;
  email: string;
}

/** A section an offer could be made in, and how many places it has left. */
export interface Seat {
  id: string;
  name: string;
  capacity: number | null;
  students: number;
  offers: number;
  /** Null when the section has no limit. */
  left: number | null;
}

/** How many applicants are at each stage, whatever the list is filtered to. */
export type StageCounts = Record<ApplicantStage, number>;

/** A column's sort key, with a leading "-" for descending: "name", "-enquired", "stage". */
export interface ApplicantQuery {
  q: string;
  /** Comma-separated stages to keep; empty for all. */
  stage: string;
  classId: string;
  sort: string;
}
