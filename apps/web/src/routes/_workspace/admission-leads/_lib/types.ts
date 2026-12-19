import type { Applicant } from "../../admissions/_lib/types";

/** The open follow-up nearest its due day, as the inbox shows it beside a lead. */
export interface LeadNextAction {
  id: string;
  title: string;
  dueOn: string | null;
  /** Open and past its due day, on the institution's calendar. */
  overdue: boolean;
}

/** One row of the leads inbox: an enquiry with the follow-up that is next due. */
export type Lead = Applicant & { nextAction: LeadNextAction | null };

/** What the leads list is asked: text, the stages, the group, the source, the owner, a page. */
export interface LeadQuery {
  q: string;
  /** Comma-separated stages to keep; the inbox opens on "enquiry". */
  stage: string;
  classId: string;
  /** "mine", "unassigned", a member's id, or "" for everyone's. */
  owner: string;
  /** Comma-separated sources to keep; empty for all. */
  source: string;
  /** "true" for leads whose follow-up is already late; "" for any. */
  overdue: string;
  sort: string;
}
