/**
 * Messages (master spec M20): conversations between the institution's staff and the adults
 * responsible for one child. A conversation is its own record, apart from notices (the official
 * record) and campaigns (broadcasts). A message is never edited or removed, so what was said, to
 * whom, and what became of each delivery stays a record. The rules here are shared by the API,
 * which enforces them, and the screens, which say what is wrong before a request is sent.
 */

export type ConversationStatus = "open" | "closed";
export type MessageSide = "staff" | "family";
type DeliveryChannel = "app" | "email";

/**
 * How far a delivery got. A delivery is only as far along as the last thing known for sure: handed
 * over (`sent`), taken by the mail provider (`accepted`), in front of the recipient (`delivered`),
 * opened by them (`read`), or confirmed by them (`acknowledged`). `failed` is a delivery the
 * provider refused.
 */
export type DeliveryStage = "failed" | "sent" | "accepted" | "delivered" | "read" | "acknowledged";

export const MESSAGE_LIMITS = {
  subject: 120,
  body: 5000,
  /** The most messages one conversation holds. */
  perConversation: 500,
  participants: 20,
  preview: 140,
} as const;

export interface DeliveryTimes {
  sentAt: string | null;
  acceptedAt: string | null;
  deliveredAt: string | null;
  readAt: string | null;
  acknowledgedAt: string | null;
  failedAt: string | null;
}

export interface DeliveryDto extends DeliveryTimes {
  id: string;
  messageId: string;
  channel: DeliveryChannel;
  recipientName: string;
  stage: DeliveryStage;
  /** Why the provider refused it, for a failed delivery. */
  failure: string;
}

export interface MessageDto {
  id: string;
  side: MessageSide;
  authorName: string;
  body: string;
  createdAt: string;
  /** Sent at once by every channel and marked so it is not missed. */
  urgent: boolean;
  /** The sender asked each reader to confirm they have read it. */
  needsAcknowledgement: boolean;
  /** Guardians who had no way to read it because they have no portal account. */
  unreachable: number;
  /** When the viewer confirmed it, for a message that asks for it. */
  acknowledgedAt: string | null;
  /** The delivery log, shown to staff only. */
  deliveries: DeliveryDto[];
}

interface PersonRef {
  id: string;
  name: string;
  admissionNumber: string;
  className: string | null;
}

export interface ConversationDto {
  id: string;
  subject: string;
  status: ConversationStatus;
  person: PersonRef;
  startedBy: MessageSide;
  createdByName: string;
  /** Staff who hold it; empty until someone takes it. */
  participants: { id: string; name: string }[];
  lastMessageAt: string;
  lastPreview: string;
  lastSide: MessageSide;
  messageCount: number;
  unread: boolean;
  urgent: boolean;
}

export interface ConversationDetailDto extends ConversationDto {
  messages: MessageDto[];
  /** Whether the viewer may reply, close it and name who holds it. */
  canManage: boolean;
}

export interface ConversationCountsDto {
  unread: number;
  unassigned: number;
  open: number;
  mine: number;
}

export interface ConversationListDto {
  conversations: ConversationDto[];
  total: number;
  counts: ConversationCountsDto;
}

export interface PortalConversationDto {
  id: string;
  subject: string;
  status: ConversationStatus;
  personId: string;
  personName: string;
  lastMessageAt: string;
  lastPreview: string;
  lastSide: MessageSide;
  messageCount: number;
  unread: boolean;
  urgent: boolean;
  /** Messages from the institution that still wait for the viewer to confirm them. */
  toAcknowledge: number;
}

export interface PortalConversationDetailDto extends PortalConversationDto {
  messages: MessageDto[];
  canReply: boolean;
}

/** The furthest a delivery got, from the times that are known. A refusal after acceptance cannot undo it. */
export function stageOf(times: DeliveryTimes): DeliveryStage {
  if (times.acknowledgedAt) return "acknowledged";
  if (times.readAt) return "read";
  if (times.deliveredAt) return "delivered";
  if (times.acceptedAt) return "accepted";
  if (times.failedAt) return "failed";
  return "sent";
}

export const STAGE_LABEL: Record<DeliveryStage, string> = {
  failed: "Not delivered",
  sent: "Sent",
  accepted: "Accepted by the mail provider",
  delivered: "Delivered",
  read: "Read",
  acknowledged: "Confirmed",
};

/** What is wrong with a message, in words; empty when it may be sent. */
export function messageProblems(input: { subject?: string; body: string }): string[] {
  const problems: string[] = [];
  if (input.subject !== undefined) {
    const subject = input.subject.trim();
    if (subject === "") problems.push("Give the conversation a topic.");
    if (subject.length > MESSAGE_LIMITS.subject)
      problems.push(`Keep the topic under ${MESSAGE_LIMITS.subject} characters.`);
  }
  const body = input.body.trim();
  if (body === "") problems.push("Write the message.");
  if (body.length > MESSAGE_LIMITS.body)
    problems.push(`Keep the message under ${MESSAGE_LIMITS.body} characters.`);
  return problems;
}

/** The start of a message for a list, on one line. */
export function previewOf(body: string): string {
  const flat = body.replace(/\s+/g, " ").trim();
  return flat.length <= MESSAGE_LIMITS.preview
    ? flat
    : `${flat.slice(0, MESSAGE_LIMITS.preview - 1).trimEnd()}…`;
}
