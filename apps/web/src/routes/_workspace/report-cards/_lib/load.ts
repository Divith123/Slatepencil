import { readFromApi } from "@/lib/api/read";
import { scopeQuery } from "./report-cards-api";
import type { ReportCard, ReportCardsOverview, Scope } from "./types";

const whole = <T>(payload: Record<string, unknown>) => payload as unknown as T;

/**
 * One group's report cards, as the screen opens. With no `classId` the server answers for the first
 * group, so the screen need not wait to learn the class list; the page checks it got the one it meant.
 */
export const loadOverview = (classId: string | undefined, scope: Scope) =>
  readFromApi<ReportCardsOverview | null>(
    `/v1/report-cards?${classId ? `classId=${encodeURIComponent(classId)}` : "first=1"}&${scopeQuery(scope)}`,
    whole<ReportCardsOverview>,
    null,
  );

/** One student's report card, to print. */
export const loadCard = (studentId: string, scope: Scope) =>
  readFromApi<ReportCard | null>(
    `/v1/report-cards/students/${encodeURIComponent(studentId)}?${scopeQuery(scope)}`,
    whole<ReportCard>,
    null,
  );

/** Every report card of a group, to print together. */
export const loadCards = (classId: string, scope: Scope) =>
  readFromApi<ReportCard[]>(
    `/v1/report-cards/cards?classId=${encodeURIComponent(classId)}&${scopeQuery(scope)}`,
    (payload) => (payload.cards as ReportCard[]) ?? [],
    [],
  );
