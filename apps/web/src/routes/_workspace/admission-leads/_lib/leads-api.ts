import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { Applicant, StageCounts } from "../../admissions/_lib/types";
import type { LeadChannel } from "./format";
import type { Lead, LeadQuery } from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;

const send = apiArea("/v1/leads", FALLBACK);

const id = encodeURIComponent;

/** One page of leads with their next follow-up, plus how many sit at each stage. */
export async function fetchLeads(
  query: LeadQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<Lead, StageCounts>> {
  const response = await send(
    `?${pageQuery(
      {
        q: query.q,
        stage: query.stage,
        classId: query.classId,
        owner: query.owner,
        source: query.source,
        overdue: query.overdue,
        sort: query.sort,
      },
      PAGE_SIZE,
      offset,
    )}`,
    { signal },
  );
  const page = (await response.json()) as {
    leads: Lead[];
    total: number;
    counts: StageCounts;
  };
  return { items: page.leads, total: page.total, meta: page.counts };
}

/** One contact with a family, kept on their timeline. */
export async function logContact(
  applicantId: string,
  body: { channel: LeadChannel; note?: string },
): Promise<Applicant> {
  const response = await send(`/${id(applicantId)}/contact`, {
    method: "POST",
    body: JSON.stringify(body),
  });
  return ((await response.json()) as { applicant: Applicant }).applicant;
}
