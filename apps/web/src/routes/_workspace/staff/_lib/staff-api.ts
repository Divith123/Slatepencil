import type { ImportReport } from "@/routes/_components/import/spreadsheet-import-panel";
import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { StaffMember, StaffQuery } from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;
const BASE = "/v1/staff";

const send = apiArea(BASE, FALLBACK);

const json = (body: unknown) => JSON.stringify(body);
const readOne = async (response: Response): Promise<StaffMember> =>
  ((await response.json()) as { staff: StaffMember }).staff;

export async function fetchStaff(
  query: StaffQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<StaffMember>> {
  const response = await send(
    `?${pageQuery(
      { q: query.q, category: query.category, status: query.status, sort: query.sort },
      PAGE_SIZE,
      offset,
    )}`,
    { signal },
  );
  const page = (await response.json()) as { staff: StaffMember[]; total: number };
  return { items: page.staff, total: page.total };
}

export async function fetchStaffMember(id: string): Promise<StaffMember> {
  return readOne(await send(`/${encodeURIComponent(id)}`));
}

export interface StaffInput {
  firstName?: string;
  lastName?: string;
  employeeId?: string;
  category?: string;
  designation?: string;
  department?: string;
  gender?: string | null;
  dateOfBirth?: string | null;
  joinedOn?: string | null;
  phone?: string;
  email?: string;
  address?: string;
  qualification?: string;
  status?: string;
}

/** What adding someone did: the record, and whether the invitation to sign in went out with it. */
export interface Created {
  staff: StaffMember;
  invited: boolean;
  inviteError?: string;
}

export async function createStaff(input: StaffInput, invite?: { role: string }): Promise<Created> {
  const response = await send("", { method: "POST", body: json({ ...input, invite }) });
  return (await response.json()) as Created;
}

export async function updateStaff(id: string, changes: StaffInput): Promise<StaffMember> {
  return readOne(
    await send(`/${encodeURIComponent(id)}`, { method: "PATCH", body: json(changes) }),
  );
}

export async function deleteStaff(ids: string[]): Promise<void> {
  await send("/delete", { method: "POST", body: json({ ids }) });
}

/** Mails the person a link to sign in with the role chosen, or mails it again. */
export async function inviteStaff(id: string, role: string): Promise<StaffMember> {
  return readOne(
    await send(`/${encodeURIComponent(id)}/invitation`, { method: "POST", body: json({ role }) }),
  );
}

export async function cancelStaffInvitation(id: string): Promise<StaffMember> {
  return readOne(await send(`/${encodeURIComponent(id)}/invitation`, { method: "DELETE" }));
}

/** Checks a spreadsheet's rows, or adds them when `dryRun` is off. */
export async function importStaff(
  rows: Record<string, string | number>[],
  options: { dryRun: boolean; repeat: boolean },
): Promise<ImportReport> {
  const response = await send("/import", { method: "POST", body: json({ rows, ...options }) });
  return (await response.json()) as ImportReport;
}
