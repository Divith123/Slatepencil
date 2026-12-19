import { apiArea, callApi, readFailure } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { PeriodId } from "@/lib/time/periods";
import type {
  AttendanceHistory,
  AttendanceStatus,
  Overview,
  PeriodRegister,
  Periods,
  Posting,
  Register,
  ReportRow,
  ReportSort,
} from "./types";

export const PAGE_SIZE = 100;
const send = apiArea("/v1/attendance", "Something went wrong. Try again.");

export async function fetchOverview(date: string): Promise<Overview> {
  return (await (await send(`/overview?date=${encodeURIComponent(date)}`)).json()) as Overview;
}

/** How many registers the last `days` school days expected and never got. */
export async function fetchPosting(days = 7): Promise<Posting> {
  return (await (await send(`/posting?days=${days}`)).json()) as Posting;
}

export interface RegisterKey {
  classId: string;
  sectionId: string | null;
  date: string;
}

export async function fetchRegister(key: RegisterKey): Promise<Register> {
  const params = new URLSearchParams({ classId: key.classId, date: key.date });
  if (key.sectionId) params.set("sectionId", key.sectionId);
  return (await (await send(`/register?${params}`)).json()) as Register;
}

export interface Mark {
  studentId: string;
  status: AttendanceStatus | null;
  note?: string;
}

/** What a save carries besides the marks: the revision it read, its batch, and why marks changed. */
export interface SaveOptions {
  /** The revision the panel read; an older one is turned away with the register as it stands. */
  revision?: number;
  /** Marks one delivery of this batch; sent again, the server answers without applying it twice. */
  batchId?: string;
  /** Why marks that stood were changed or taken back; the server asks for it when it is due. */
  reason?: string;
}

/** The register as it now stands, handed back when a save named an older revision. */
export class RegisterConflict extends Error {
  readonly register: Register;

  constructor(register: Register) {
    super("The register has changed since it was opened.");
    this.register = register;
  }
}

/** A fresh batch id, made anew for each save that is not a retry of one that may have landed. */
export const newBatchId = (): string =>
  typeof crypto !== "undefined" && "randomUUID" in crypto
    ? crypto.randomUUID()
    : `batch-${Date.now()}`;

async function putRegister(
  path: string,
  body: Record<string, unknown>,
): Promise<Register | PeriodRegister> {
  // callApi, not the throwing send wrapper: a 409 must reach this caller with its body, which
  // is the register as it now stands, not an error message.
  const response = await callApi(path, { method: "PUT", body: JSON.stringify(body) });
  if (response.status === 409) {
    throw new RegisterConflict((await response.json()) as Register);
  }
  if (!response.ok) throw await readFailure(response, "Something went wrong. Try again.");
  return (await response.json()) as Register;
}

export async function saveRegister(
  key: RegisterKey,
  entries: Mark[],
  options: SaveOptions = {},
): Promise<Register> {
  return (await putRegister("/register", {
    ...key,
    sectionId: key.sectionId ?? undefined,
    entries,
    ...options,
  })) as Register;
}

export interface PeriodKey {
  entryId: string;
  date: string;
}

export async function fetchPeriods(date: string): Promise<Periods> {
  return (await (await send(`/periods?date=${encodeURIComponent(date)}`)).json()) as Periods;
}

export async function fetchPeriodRegister(key: PeriodKey): Promise<PeriodRegister> {
  const params = new URLSearchParams({ entryId: key.entryId, date: key.date });
  return (await (await send(`/period-register?${params}`)).json()) as PeriodRegister;
}

export async function savePeriodRegister(
  key: PeriodKey,
  entries: Mark[],
  options: SaveOptions = {},
): Promise<PeriodRegister> {
  return (await putRegister("/period-register", { ...key, entries, ...options })) as PeriodRegister;
}

export interface ReportQuery {
  q: string;
  classId: string;
  /** Which attendance rate to cut off at, as a percentage; empty for everyone. */
  below: string;
  sort: ReportSort;
  period: PeriodId;
  from: string;
  to: string;
}

export async function fetchReport(
  query: ReportQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<ReportRow, { from: string; to: string }>> {
  const { q, classId, below, sort, from, to } = query;
  const response = await send(
    `/report?${pageQuery({ q, classId, below, sort, from, to }, PAGE_SIZE, offset)}`,
    { signal },
  );
  const page = (await response.json()) as {
    rows: (Omit<ReportRow, "id"> & { studentId: string })[];
    total: number;
    from: string;
    to: string;
  };
  return {
    items: page.rows.map((row) => Object.assign(row, { id: row.studentId })),
    total: page.total,
    meta: { from: page.from, to: page.to },
  };
}

export async function fetchHistory(
  studentId: string,
  from: string,
  to: string,
): Promise<AttendanceHistory> {
  const params = new URLSearchParams({ from, to });
  return (await (
    await send(`/students/${encodeURIComponent(studentId)}?${params}`)
  ).json()) as AttendanceHistory;
}
