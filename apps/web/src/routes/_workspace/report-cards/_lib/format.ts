import type { ReportCard } from "./types";

/** What became of a student at the end of the year, in a line. */
export function outcomeLine(outcome: NonNullable<ReportCard["outcome"]>): string {
  switch (outcome.kind) {
    case "promoted":
      return `Moved up to ${outcome.movedTo}`;
    case "repeated":
      return `Stays in ${outcome.movedTo}`;
    case "graduated":
      return "Graduated";
    case "left":
      return "Left";
  }
}

/** The subjects of a card's exams, in the order they are first met. */
export function subjectsOf(card: Pick<ReportCard, "exams">): string[] {
  return [
    ...new Set(card.exams.flatMap((entry) => entry.subjects.map((subject) => subject.subject))),
  ];
}

/** "Term 1 · 2026–27", or the year alone when the card covers all of it. */
export const coverOf = (card: Pick<ReportCard, "year" | "term">): string =>
  card.term ? `${card.term.name} · ${card.year.name}` : card.year.name;

/** The days of attendance, in a line: "92% · 46 of 50 days (2 late, 4 absent)". */
export function attendanceLine(attendance: ReportCard["attendance"]): string {
  if (attendance.marked === 0) return "Not marked";
  const there = attendance.present + attendance.late;
  const missed = [
    attendance.late > 0 ? `${attendance.late} late` : "",
    attendance.absent > 0 ? `${attendance.absent} absent` : "",
    attendance.leave > 0 ? `${attendance.leave} on leave` : "",
  ].filter(Boolean);
  return `${attendance.percent}% · ${there} of ${attendance.marked} days${missed.length > 0 ? ` (${missed.join(", ")})` : ""}`;
}
