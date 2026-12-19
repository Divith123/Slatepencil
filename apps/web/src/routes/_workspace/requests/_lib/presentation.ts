import {
  REQUEST_TYPES,
  STATUS_LABELS,
  requestLabel,
  type RequestChannel,
  type RequestDto,
  type RequestStatus,
  type RequestType,
} from "@/lib/domain/requests";
import {
  IconBus,
  IconCalendar,
  IconCertificate,
  IconEdit,
  IconFlag,
  IconTicket,
  IconWallet,
  type IconComponent,
  type ThemeColor,
} from "@repo/ui";

/** The colour of a status means the same in the list, the panel and the portal. */
export const STATUS_COLORS: Record<RequestStatus, ThemeColor> = {
  open: "sky",
  "in-progress": "purple",
  approved: "green",
  declined: "red",
  resolved: "green",
  withdrawn: "gray",
};

export const TYPE_ICONS: Record<RequestType, IconComponent> = {
  leave: IconCalendar,
  certificate: IconCertificate,
  fee: IconWallet,
  transport: IconBus,
  records: IconEdit,
  complaint: IconFlag,
  other: IconTicket,
};

export const CHANNEL_LABELS: Record<RequestChannel, string> = {
  desk: "At the desk",
  portal: "Parent portal",
  phone: "By phone",
  email: "By e-mail",
};

export const typeLabel = (type: RequestType) => REQUEST_TYPES[type].label;
export const statusLabel = (status: RequestStatus) => STATUS_LABELS[status];
export { requestLabel };

/** Who the person deciding is, as the types table and the new-request form say it. */
export const DECIDERS: Record<RequestType, string> = {
  leave: "Those who keep attendance",
  certificate: "The office",
  fee: "Accounts",
  transport: "Administrators",
  records: "The office",
  complaint: "Administrators only",
  other: "The office",
};

/**
 * How the due day reads in the list: "Overdue" or "Due today", and nothing otherwise.
 * A closed request has nothing due.
 */
export function dueLabel(request: Pick<RequestDto, "dueOn" | "overdue" | "status">, today: string) {
  if (request.status !== "open" && request.status !== "in-progress") return null;
  if (request.overdue) return { text: "Overdue", color: "danger" as const };
  if (request.dueOn === today) return { text: "Due today", color: "warning" as const };
  return null;
}
