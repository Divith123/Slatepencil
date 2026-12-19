import { apiArea } from "@/lib/api/client";
import type {
  ClosureReport,
  RolloverPlan,
  RolloverPreview,
  Term,
  TermInput,
  YearDetail,
  YearInput,
} from "./types";

const FALLBACK = "Something went wrong. Try again.";
const years = apiArea("/v1/academic-years", FALLBACK);
const rollover = apiArea("/v1/rollover", FALLBACK);

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const readYear = async (response: Response): Promise<YearDetail> =>
  ((await response.json()) as { year: YearDetail }).year;

export const fetchYear = async (yearId: string) => readYear(await years(`/${id(yearId)}`));

export const createYear = async (input: YearInput) =>
  readYear(await years("", { method: "POST", body: json(input) }));

export const updateYear = async (yearId: string, input: YearInput) =>
  readYear(await years(`/${id(yearId)}`, { method: "PATCH", body: json(input) }));

export const makeCurrent = async (yearId: string) =>
  readYear(await years(`/${id(yearId)}/make-current`, { method: "POST" }));

export async function fetchClosure(yearId: string): Promise<ClosureReport> {
  return (await (await years(`/${id(yearId)}/closure-checks`)).json()) as ClosureReport;
}

export const closeYear = async (yearId: string) =>
  readYear(await years(`/${id(yearId)}/close`, { method: "POST" }));

export const reopenYear = async (yearId: string, reason: string) =>
  readYear(await years(`/${id(yearId)}/reopen`, { method: "POST", body: json({ reason }) }));

export async function addTerm(yearId: string, input: TermInput): Promise<Term> {
  const response = await years(`/${id(yearId)}/periods`, { method: "POST", body: json(input) });
  return ((await response.json()) as { period: Term }).period;
}

export async function updateTerm(yearId: string, termId: string, input: TermInput): Promise<Term> {
  const response = await years(`/${id(yearId)}/periods/${id(termId)}`, {
    method: "PATCH",
    body: json(input),
  });
  return ((await response.json()) as { period: Term }).period;
}

export async function deleteTerm(yearId: string, termId: string): Promise<void> {
  await years(`/${id(yearId)}/periods/${id(termId)}`, { method: "DELETE" });
}

export async function previewRollover(
  plan: RolloverPlan,
  signal?: AbortSignal,
): Promise<RolloverPreview> {
  const response = await rollover("/preview", { method: "POST", body: json(plan), signal });
  return (await response.json()) as RolloverPreview;
}

export async function startYear(
  plan: RolloverPlan,
  confirm: string,
): Promise<{ year: { id: string; name: string }; counts: Record<string, number> }> {
  const response = await rollover("", { method: "POST", body: json({ ...plan, confirm }) });
  return (await response.json()) as {
    year: { id: string; name: string };
    counts: Record<string, number>;
  };
}
