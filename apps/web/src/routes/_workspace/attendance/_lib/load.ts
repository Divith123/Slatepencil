import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE } from "./attendance-api";
import type { Overview, Periods, Posting, ReportRow } from "./types";

/** The registers for a day (today when no date is given), with how far along each is. */
export const loadOverview = (date?: string) =>
  readFromApi<Overview | null>(
    `/v1/attendance/overview${date ? `?date=${encodeURIComponent(date)}` : ""}`,
    (payload) => payload as unknown as Overview,
    null,
  );

/** The lessons the timetable holds on a day (today when no date is given), with each register's reach. */
export const loadPeriods = (date?: string) =>
  readFromApi<Periods | null>(
    `/v1/attendance/periods${date ? `?date=${encodeURIComponent(date)}` : ""}`,
    (payload) => payload as unknown as Periods,
    null,
  );

/** How many registers the last week of school days expected and never got. */
export const loadPosting = () =>
  readFromApi<Posting | null>(
    "/v1/attendance/posting?days=7",
    (payload) => payload as unknown as Posting,
    null,
  );

/** The first page of the attendance report for the current month, lowest attendance first. */
export const loadReport = () =>
  readFromApi<{ rows: ReportRow[]; total: number; from: string; to: string }>(
    `/v1/attendance/report?sort=attendance&limit=${PAGE_SIZE}`,
    (payload) => ({
      rows: ((payload.rows as (Omit<ReportRow, "id"> & { studentId: string })[]) ?? []).map((row) =>
        Object.assign(row, { id: row.studentId }),
      ),
      total: Number(payload.total) || 0,
      from: String(payload.from ?? ""),
      to: String(payload.to ?? ""),
    }),
    { rows: [], total: 0, from: "", to: "" },
  );
