/**
 * Requests as they cross the API. A request is something a person asks the institution for (leave,
 * a certificate, a change to their details) or raises with it (a complaint). Each type has its own
 * decision owners, a service time and a way to be closed, so routing is the same every time.
 */

export type RequestType =
  "leave" | "certificate" | "fee" | "transport" | "records" | "complaint" | "other";

export type RequestStatus =
  "open" | "in-progress" | "approved" | "declined" | "resolved" | "withdrawn";

export type RequestPriority = "normal" | "urgent";

/** Where it came in: the front desk, the parent portal, a call or an email. */
export type RequestChannel = "desk" | "portal" | "phone" | "email";

export interface RequestTypeInfo {
  label: string;
  /** What the person is asking for, as a form hint: a phrase template (`phrase`). */
  hint: string;
  /** Days from being raised to being due; an urgent request gets half. */
  serviceDays: number;
  /** `decide` ends approved or declined; `resolve` ends resolved. */
  outcome: "decide" | "resolve";
  /** A request about one student needs one; a leave also needs its days. */
  needsStudent: boolean;
  needsDates: boolean;
  /** Read only by its decision owners and the person who raised it. */
  confidential: boolean;
}

export const REQUEST_TYPES: Record<RequestType, RequestTypeInfo> = {
  leave: {
    label: "Leave",
    hint: "Days {a person} will be away, and why",
    serviceDays: 1,
    outcome: "decide",
    needsStudent: true,
    needsDates: true,
    confidential: false,
  },
  certificate: {
    label: "Certificate or letter",
    hint: "A transfer certificate, a letter confirming enrolment or any letter from the {institution}",
    serviceDays: 5,
    outcome: "resolve",
    needsStudent: true,
    needsDates: false,
    confidential: false,
  },
  fee: {
    label: "Fee query",
    hint: "A concession, an instalment plan or a question about a bill",
    serviceDays: 3,
    outcome: "decide",
    needsStudent: true,
    needsDates: false,
    confidential: false,
  },
  transport: {
    label: "Transport change",
    hint: "A new stop, a route change or stopping the bus",
    serviceDays: 5,
    outcome: "decide",
    needsStudent: true,
    needsDates: false,
    confidential: false,
  },
  records: {
    label: "Correct details",
    hint: "A wrong name, date of birth, address or phone number",
    serviceDays: 3,
    outcome: "resolve",
    needsStudent: true,
    needsDates: false,
    confidential: false,
  },
  complaint: {
    label: "Complaint",
    hint: "Something that went wrong, for the {head} to look into",
    serviceDays: 7,
    outcome: "resolve",
    needsStudent: false,
    needsDates: false,
    confidential: true,
  },
  other: {
    label: "General",
    hint: "Anything else",
    serviceDays: 5,
    outcome: "resolve",
    needsStudent: false,
    needsDates: false,
    confidential: false,
  },
};

export const REQUEST_TYPE_IDS = Object.keys(REQUEST_TYPES) as RequestType[];

export const STATUS_LABELS: Record<RequestStatus, string> = {
  open: "Open",
  "in-progress": "In progress",
  approved: "Approved",
  declined: "Declined",
  resolved: "Resolved",
  withdrawn: "Withdrawn",
};

/** Still waiting for the institution. */
const OPEN_STATUSES = ["open", "in-progress"] as const satisfies readonly RequestStatus[];

export const isOpen = (status: RequestStatus): boolean =>
  (OPEN_STATUSES as readonly RequestStatus[]).includes(status);

/** Days a request has before it is due. */
export const serviceDaysOf = (type: RequestType, priority: RequestPriority): number => {
  const days = REQUEST_TYPES[type].serviceDays;
  return priority === "urgent" ? Math.max(1, Math.floor(days / 2)) : days;
};

/** `REQ-0042`: the number people quote on the phone. */
export const requestLabel = (number: number): string => `REQ-${String(number).padStart(4, "0")}`;

/** Open and past its due day, on the institution's calendar. */
export const isOverdue = (
  request: { status: RequestStatus; dueOn: string },
  today: string,
): boolean => isOpen(request.status) && request.dueOn < today;

/** One line of a request's timeline. */
export interface RequestUpdateDto {
  id: string;
  kind: "raised" | "comment" | "status" | "assigned" | "escalated";
  body: string;
  /** A note between staff: never shown to the person who raised it from the portal. */
  internal: boolean;
  authorName: string;
  createdAt: string;
}

/** A request as staff see it. */
export interface RequestDto {
  id: string;
  number: number;
  type: RequestType;
  subject: string;
  details: string;
  status: RequestStatus;
  priority: RequestPriority;
  channel: RequestChannel;
  student: { id: string; name: string; className: string } | null;
  fromDate: string | null;
  toDate: string | null;
  raisedBy: { kind: "staff" | "guardian"; name: string };
  assignee: { id: string; name: string } | null;
  dueOn: string;
  overdue: boolean;
  escalated: boolean;
  decidedByName: string;
  decisionNote: string;
  createdAt: string;
  /** What the person asking may do with it. */
  can: { handle: boolean; escalate: boolean; withdraw: boolean; remove: boolean };
}

/** A request with its timeline, as one opens. */
export interface RequestDetailDto extends RequestDto {
  updates: RequestUpdateDto[];
  /** Certificates prepared for it, for a request for a certificate. */
  certificates: { id: string; number: string | null; status: "draft" | "issued" | "revoked" }[];
}

/** How many requests wait in each queue, for the strip above the list. */
export interface RequestCountsDto {
  needsMe: number;
  overdue: number;
  escalated: number;
  dueToday: number;
}

/** A request as the parent who raised it sees it: no staff notes, no names of who handles it. */
export interface PortalRequestDto {
  id: string;
  number: number;
  type: RequestType;
  subject: string;
  details: string;
  status: RequestStatus;
  student: { id: string; name: string } | null;
  fromDate: string | null;
  toDate: string | null;
  dueOn: string;
  decisionNote: string;
  createdAt: string;
  updates: RequestUpdateDto[];
  /** Certificates issued for it and still standing, each with the code anyone can check it by. */
  certificates: { number: string; code: string }[];
  canWithdraw: boolean;
}
