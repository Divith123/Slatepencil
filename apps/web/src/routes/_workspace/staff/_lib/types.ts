import type { Gender } from "@/lib/directory/students";
export type StaffCategory = "teaching" | "administrative" | "support";
export type StaffStatus = "active" | "on-leave" | "left";

/** Whether a staff member can sign in, judged by their email address. */
export type StaffAccess =
  | { state: "none" }
  | { state: "invited"; role: string; roleLabel: string; invitationId: string; expired: boolean }
  | { state: "member"; role: string; roleLabel: string };

export interface StaffMember {
  id: string;
  employeeId: string | null;
  firstName: string;
  lastName: string;
  category: StaffCategory;
  designation: string;
  department: string;
  gender: Gender | null;
  /** `YYYY-MM-DD`. */
  dateOfBirth: string | null;
  joinedOn: string | null;
  phone: string;
  email: string;
  address: string;
  qualification: string;
  status: StaffStatus;
  access: StaffAccess;
}

/** A column's sort key, with a leading "-" for descending: "name", "-joined", "recent". */
type StaffSort = string;

export interface StaffQuery {
  q: string;
  /** Comma-separated types of work to keep; empty for all. */
  category: string;
  /** Comma-separated statuses to keep; empty for all. */
  status: string;
  sort: StaffSort;
}

/** A role someone can be invited with. */
export interface InviteRole {
  id: string;
  label: string;
  description: string;
}
