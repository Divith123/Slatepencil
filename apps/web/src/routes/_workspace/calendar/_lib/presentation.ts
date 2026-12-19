import type {
  CalendarAudience,
  CalendarEntryType,
  CalendarItemDto,
  CalendarLayer,
} from "@/lib/domain/calendar";
import type { ThemeColor } from "@repo/ui";

import type { Terms } from "@/lib/institution/terms";

/** The colour of each source: it means the same on every screen. */
const LAYER_COLORS: Record<CalendarLayer, ThemeColor> = {
  school: "purple",
  terms: "gray",
  exams: "orange",
  fees: "green",
  tasks: "sky",
};

/** How each source is named, in the institution's words: a college's own calendar, its exams. */
export function layerLabel(layer: CalendarLayer, terms: Terms): string {
  switch (layer) {
    case "school":
      return `${terms.institution.one} calendar`;
    case "terms":
      return terms.term.many;
    case "exams":
      return terms.exam.many;
    case "fees":
      return "Fee due dates";
    case "tasks":
      return "My tasks";
  }
}

/** The kinds of entry, in the institution's words: a coaching centre has a test week. */
export function typeLabels(terms: Terms): Record<CalendarEntryType, string> {
  return {
    holiday: "Holiday",
    vacation: "Vacation",
    closure: "Closure",
    event: "Event",
    meeting: "Meeting",
    exam: `${terms.exam.one} week`,
  };
}

/** "School closed", "College closed", "Centre closed". */
export const closedLabel = (terms: Terms) => `${terms.institution.one} closed`;

/** Days off take the red that marks the institution as closed; the rest take their layer's colour. */
export function colorOf(item: Pick<CalendarItemDto, "layer" | "type">): ThemeColor {
  if (item.layer === "school" && ["holiday", "vacation", "closure"].includes(item.type)) {
    return "red";
  }
  return LAYER_COLORS[item.layer];
}

export const AUDIENCE_LABELS: Record<CalendarAudience, string> = {
  everyone: "Everyone",
  staff: "Staff only",
};

/** "09:00 to 10:30", or "All day". */
export const timeLabel = (item: Pick<CalendarItemDto, "startTime" | "endTime">) =>
  item.startTime && item.endTime ? `${item.startTime} to ${item.endTime}` : "All day";
