import { apiArea } from "@/lib/api/client";
import type { ReportCardsOverview, Scope } from "./types";

const send = apiArea("/v1/report-cards", "Something went wrong. Try again.");

const json = (body: unknown) => JSON.stringify(body);

/** The part of an address that says which year and term. */
export const scopeQuery = (scope: Scope): string => {
  const query = new URLSearchParams();
  if (scope.yearId) query.set("yearId", scope.yearId);
  if (scope.termId) query.set("termId", scope.termId);
  return query.toString();
};

/** The address of the page that sets report cards out to print, for one student or a whole group. */
export function printHref(
  who: { studentId: string } | { classId: string },
  scope: Scope,
  print = false,
): string {
  const query = new URLSearchParams(
    "studentId" in who ? { student: who.studentId } : { class: who.classId },
  );
  if (scope.yearId) query.set("year", scope.yearId);
  if (scope.termId) query.set("term", scope.termId);
  if (print) query.set("print", "1");
  return `/report-card?${query.toString()}`;
}

/** The address of the screen of a group's report cards, with the year and term it was showing. */
export function screenHref(classId: string, scope: Scope): string {
  const query = new URLSearchParams({ class: classId });
  if (scope.yearId) query.set("year", scope.yearId);
  if (scope.termId) query.set("term", scope.termId);
  return `/report-cards?${query.toString()}`;
}

export async function fetchOverview(
  classId: string,
  scope: Scope,
  signal?: AbortSignal,
): Promise<ReportCardsOverview> {
  const response = await send(
    `?${new URLSearchParams({ classId }).toString()}&${scopeQuery(scope)}`,
    { signal },
  );
  return (await response.json()) as ReportCardsOverview;
}

export async function saveRemarks(
  studentId: string,
  scope: Scope,
  remarks: { teacher?: string; principal?: string },
): Promise<void> {
  await send(`/students/${encodeURIComponent(studentId)}/remarks?${scopeQuery(scope)}`, {
    method: "PATCH",
    body: json(remarks),
  });
}

export async function setShared(classId: string, scope: Scope, shared: boolean): Promise<void> {
  await send(shared ? "/release" : "/unrelease", {
    method: "POST",
    body: json({ classId, ...scope }),
  });
}
