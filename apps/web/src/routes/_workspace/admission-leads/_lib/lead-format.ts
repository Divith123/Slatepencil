import { DEFAULT_DATE_FORMAT, formatDateAs, type DateFormat } from "@/lib/domain/calendar";
import type { Lead } from "./types";

/**
 * The follow-up beside a lead: a late one says so before anything else, then the title and the
 * day it is due. An open follow-up without a day is still worth showing; no follow-up is blank.
 */
export function followUpText(
  action: Lead["nextAction"],
  format: DateFormat = DEFAULT_DATE_FORMAT,
): string {
  if (action === null) return "";
  const due = action.dueOn === null ? "" : formatDateAs(action.dueOn, format);
  const line = due === "" ? action.title : `${action.title} · ${due}`;
  return action.overdue ? `Late: ${line}` : line;
}

/** The day a family was first reached, or the fact that they were not. */
export const contactText = (
  contactedOn: string | null,
  format: DateFormat = DEFAULT_DATE_FORMAT,
): string => (contactedOn === null ? "Not contacted" : formatDateAs(contactedOn, format));
