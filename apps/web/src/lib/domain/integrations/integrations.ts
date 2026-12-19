/**
 * Integrations and API (master spec M47): other systems read an institution's records with a key
 * that has only the access it was given, and are told when something happens by a signed webhook
 * that is retried and logged. Keys are shown once, kept as a hash, rotated and revoked; every
 * management action has a name beside it; and a failing endpoint has an owner who is told. The
 * rules here are shared by the API, which enforces them, and the screens, which say what is wrong
 * before a request is sent.
 */

/** Labels are phrase templates: the institution's own words go in where the concepts are. */
export const API_SCOPES = [
  {
    id: "org.read",
    label: "The {institution} and its calendar",
    detail: "Its name, its {academicYear.many} and {term.many}.",
  },
  {
    id: "classes.read",
    label: "{Group.many} and enrolments",
    detail: "Each {group}, and which {person} is enrolled in it.",
  },
  {
    id: "students.read",
    label: "{Person.many}",
    detail: "Names, {idNumber}, dates of birth and enrolment status.",
  },
  {
    id: "guardians.read",
    label: "{Guardian.many}",
    detail:
      "Names, relations, phone numbers and email addresses of the adults responsible for a {person}.",
  },
  {
    id: "staff.read",
    label: "{Staff}",
    detail: "Names, job titles and contact details of the people who work there.",
  },
] as const;

type ApiScope = (typeof API_SCOPES)[number]["id"];

export const EVENT_TYPES = [
  { id: "student.created", label: "A {person} is added" },
  { id: "student.updated", label: "A {person}'s details change" },
  { id: "student.deleted", label: "A {person} is removed" },
  { id: "payment.recorded", label: "A payment is recorded" },
  { id: "notice.published", label: "A {notice} is published" },
] as const;

type EventType = (typeof EVENT_TYPES)[number]["id"];

export const INTEGRATION_LIMITS = {
  name: 80,
  description: 300,
  url: 500,
  clients: 20,
  webhooks: 10,
  /** The days a key may be valid for, at the most. */
  keyDaysMax: 730,
  /** Attempts at one delivery, the first included. */
  attempts: 6,
  /** Failed attempts in a row, across deliveries, before an endpoint is paused and its owner told. */
  pauseAfterFailures: 10,
  /** The hours a replaced signing secret keeps signing beside the new one. */
  rotationGraceHours: 24,
  /** The days a delivery and its attempts are kept. */
  deliveryKeepDays: 30,
  /** The seconds a receiver has to answer. */
  timeoutSeconds: 10,
} as const;

/** Minutes to wait before attempt 2, 3 and so on. */
const RETRY_MINUTES = [1, 5, 30, 120, 360] as const;

/**
 * Minutes until the next attempt, given how many have been made; null once they are used up. The
 * delays only ever grow, so a struggling receiver is given room.
 */
export function retryDelayMinutes(attemptsMade: number): number | null {
  if (attemptsMade < 1 || attemptsMade >= INTEGRATION_LIMITS.attempts) return null;
  return RETRY_MINUTES[attemptsMade - 1] ?? null;
}

export type ClientStatus = "active" | "revoked" | "expired";
export type EndpointStatus = "active" | "paused" | "attention";
export type DeliveryStatus = "pending" | "delivered" | "failed";

interface PersonRef {
  id: string;
  name: string;
}

export interface ClientInput {
  name: string;
  description: string;
  scopes: ApiScope[];
  /** The last day the key works, `YYYY-MM-DD`; null for no end. */
  expiresOn: string | null;
  ownerId: string | null;
}

export interface ClientDto extends Omit<ClientInput, "ownerId"> {
  id: string;
  status: ClientStatus;
  /** The start of the key, enough to recognise it by. The rest is never kept. */
  keyPrefix: string;
  owner: PersonRef | null;
  lastUsedAt: string | null;
  /** Set while the key a rotation replaced still works beside the new one. */
  previousKeyUntil: string | null;
  rotatedAt: string | null;
  revokedAt: string | null;
  createdByName: string;
  createdAt: string;
}

/** A new or replaced key, with the one chance to read it. */
export interface IssuedKeyDto {
  client: ClientDto;
  key: string;
}

export interface WebhookInput {
  name: string;
  url: string;
  events: EventType[];
  ownerId: string | null;
}

export interface WebhookDto extends Omit<WebhookInput, "ownerId"> {
  id: string;
  status: EndpointStatus;
  owner: PersonRef | null;
  /** The last characters of the signing secret, to tell two apart. */
  secretHint: string;
  secretRotatedAt: string | null;
  consecutiveFailures: number;
  pausedReason: string;
  delivered7d: number;
  failed7d: number;
  /** Delivered out of those that finished, in the last week; null when nothing has finished. */
  successRate: number | null;
  lastDeliveryAt: string | null;
  createdByName: string;
  createdAt: string;
}

export interface IssuedSecretDto {
  webhook: WebhookDto;
  secret: string;
}

export interface DeliveryDto {
  id: string;
  eventId: string;
  type: string;
  status: DeliveryStatus;
  attempts: number;
  /** The status the receiver answered with on the last attempt. */
  responseStatus: number | null;
  error: string;
  /** Each attempt, oldest first. */
  log: AttemptDto[];
  /** When the next attempt is due, for a delivery still being tried. */
  nextAttemptAt: string | null;
  createdAt: string;
  deliveredAt: string | null;
}

interface AttemptDto {
  at: string;
  /** What the receiver answered; null when it could not be reached. */
  status: number | null;
  ms: number;
  error: string;
}

export interface AuditDto {
  id: string;
  subject: "key" | "webhook";
  subjectName: string;
  action: string;
  actorName: string;
  detail: string;
  at: string;
}

export interface IntegrationsOverviewDto {
  /** Where the API lives, for the examples on the page. */
  apiBase: string;
  /** Whether a plain-http address may be used for a webhook, which only a development server allows. */
  allowInsecure: boolean;
  clients: number;
  activeClients: number;
  endpoints: number;
  needAttention: number;
  delivered7d: number;
  failed7d: number;
  successRate: number | null;
}

/** The share of finished deliveries that were delivered, as a whole percent. */
export function successRate(delivered: number, failed: number): number | null {
  const finished = delivered + failed;
  return finished === 0 ? null : Math.round((delivered / finished) * 100);
}
