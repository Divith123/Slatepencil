import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type {
  Applicant,
  ApplicantQuery,
  ApplicantStage,
  LeadMatch,
  PaperStatus,
  Seat,
  StageCounts,
} from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;
const BASE = "/v1/admissions";

const send = apiArea(BASE, FALLBACK);
const sendLeads = apiArea("/v1/leads", FALLBACK);

const json = (body: unknown) => JSON.stringify(body);
const readOne = async (response: Response): Promise<Applicant> =>
  ((await response.json()) as { applicant: Applicant }).applicant;
const id = encodeURIComponent;

export async function fetchApplicants(
  query: ApplicantQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<Applicant, StageCounts>> {
  const response = await send(
    `?${pageQuery(
      { q: query.q, stage: query.stage, classId: query.classId, sort: query.sort },
      PAGE_SIZE,
      offset,
    )}`,
    { signal },
  );
  const page = (await response.json()) as {
    applicants: Applicant[];
    total: number;
    counts: StageCounts;
  };
  return { items: page.applicants, total: page.total, meta: page.counts };
}

/** How many cards a column of the board loads at a time. */
// The API starts every column with this many cards too (`BOARD_CARDS` in the admissions controller).
const BOARD_PAGE = 20;

/** One page of one stage, for the board: newest first, narrowed by the search and the class. */
export async function fetchStagePage(
  stage: ApplicantStage,
  filters: { q: string; classId: string },
  offset: number,
  signal?: AbortSignal,
): Promise<{ items: Applicant[]; total: number }> {
  const response = await send(
    `?${pageQuery({ ...filters, stage, sort: "recent" }, BOARD_PAGE, offset)}`,
    { signal },
  );
  const page = (await response.json()) as { applicants: Applicant[]; total: number };
  return { items: page.applicants, total: page.total };
}

/** The first cards of every stage in one request, newest first, narrowed by the search and the class. */
export async function fetchBoard(filters: {
  q: string;
  classId: string;
}): Promise<Record<ApplicantStage, { items: Applicant[]; total: number }>> {
  const params = new URLSearchParams();
  if (filters.q.trim() !== "") params.set("q", filters.q.trim());
  if (filters.classId !== "") params.set("classId", filters.classId);
  const response = await send(`/board${params.size > 0 ? `?${params}` : ""}`);
  const board = (await response.json()) as Record<
    string,
    { applicants: Applicant[]; total: number }
  >;
  return Object.fromEntries(
    Object.entries(board).map(([stage, page]) => [
      stage,
      { items: page.applicants, total: page.total },
    ]),
  ) as Record<ApplicantStage, { items: Applicant[]; total: number }>;
}

export async function fetchApplicant(applicantId: string): Promise<Applicant> {
  return readOne(await send(`/${id(applicantId)}`));
}

export interface ApplicantInput {
  firstName?: string;
  lastName?: string;
  gender?: string | null;
  dateOfBirth?: string | null;
  guardianName?: string;
  guardianRelation?: string;
  phone?: string;
  email?: string;
  address?: string;
  classId?: string | null;
  source?: string;
  campaign?: string;
  /** A team member's id to hand the enquiry to, or null to leave it nobody's. */
  ownerId?: string | null;
}

/** Families an enquiry may already be on file for, by its phone number or address. */
export async function fetchLeadMatches(
  phone: string,
  email: string,
  signal?: AbortSignal,
): Promise<LeadMatch[]> {
  const params = new URLSearchParams();
  if (phone.trim() !== "") params.set("phone", phone.trim());
  if (email.trim() !== "") params.set("email", email.trim());
  if (params.size === 0) return [];
  const response = await sendLeads(`/matches?${params}`, { signal });
  return ((await response.json()) as { matches: LeadMatch[] }).matches;
}

export async function createApplicant(input: ApplicantInput): Promise<Applicant> {
  return readOne(await send("", { method: "POST", body: json(input) }));
}

export async function updateApplicant(
  applicantId: string,
  changes: ApplicantInput,
): Promise<Applicant> {
  return readOne(await send(`/${id(applicantId)}`, { method: "PATCH", body: json(changes) }));
}

export async function deleteApplicants(ids: readonly string[]): Promise<void> {
  await send("/delete", { method: "POST", body: json({ ids }) });
}

export async function moveApplicant(
  applicantId: string,
  to: ApplicantStage,
  extra: { reason?: string; sectionId?: string } = {},
): Promise<Applicant> {
  return readOne(
    await send(`/${id(applicantId)}/move`, { method: "POST", body: json({ to, ...extra }) }),
  );
}

export async function enrollApplicant(
  applicantId: string,
  admissionNumber: string,
): Promise<{ applicant: Applicant; studentId: string }> {
  const response = await send(`/${id(applicantId)}/enroll`, {
    method: "POST",
    body: json({ admissionNumber }),
  });
  return (await response.json()) as { applicant: Applicant; studentId: string };
}

export async function fetchSeats(applicantId: string): Promise<Seat[]> {
  const response = await send(`/${id(applicantId)}/seats`);
  return ((await response.json()) as { seats: Seat[] }).seats;
}

export async function addPaper(applicantId: string, name: string): Promise<Applicant> {
  return readOne(
    await send(`/${id(applicantId)}/papers`, { method: "POST", body: json({ name }) }),
  );
}

export async function setPaper(
  applicantId: string,
  paperId: string,
  status: PaperStatus,
): Promise<Applicant> {
  return readOne(
    await send(`/${id(applicantId)}/papers/${id(paperId)}`, {
      method: "PATCH",
      body: json({ status }),
    }),
  );
}

export async function removePaper(applicantId: string, paperId: string): Promise<Applicant> {
  return readOne(await send(`/${id(applicantId)}/papers/${id(paperId)}`, { method: "DELETE" }));
}
