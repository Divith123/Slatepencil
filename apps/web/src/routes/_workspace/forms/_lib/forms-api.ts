import type {
  FormDetailDto,
  FormInput,
  FormListDto,
  FormCountsDto,
  FormDto,
  FormSummaryDto,
  RecipientCountsDto,
  RecipientDto,
  RecipientListDto,
  ResponseListDto,
} from "@/lib/domain/forms";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { FormFilters, RecipientFilters, ResponseFilters } from "./types";

export const PAGE_SIZE = 50;

const send = apiArea("/v1/forms", "Forms could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const one = async (response: Response): Promise<FormDetailDto> =>
  ((await response.json()) as { form: FormDetailDto }).form;

export async function fetchForms(
  query: FormFilters & { q: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<FormDto, FormCountsDto>> {
  const response = await send(`?${pageQuery(query, PAGE_SIZE, offset)}`, { signal });
  const page = (await response.json()) as FormListDto;
  return { items: page.forms, total: page.total, meta: page.counts };
}

export async function fetchRecipients(
  { formId, ...query }: RecipientFilters & { q: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<RecipientDto, RecipientCountsDto>> {
  const response = await send(`/${id(formId)}/recipients?${pageQuery(query, PAGE_SIZE, offset)}`, {
    signal,
  });
  const page = (await response.json()) as RecipientListDto;
  return { items: page.recipients, total: page.total, meta: page.counts };
}

export async function fetchResponses(
  { formId }: ResponseFilters & { q: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<ResponseListDto["responses"][number], ResponseListDto["questions"]>> {
  const response = await send(`/${id(formId)}/responses?${pageQuery({}, PAGE_SIZE, offset)}`, {
    signal,
  });
  const page = (await response.json()) as ResponseListDto;
  return { items: page.responses, total: page.total, meta: page.questions };
}

export async function fetchSummary(formId: string, signal?: AbortSignal): Promise<FormSummaryDto> {
  return (await (await send(`/${id(formId)}/summary`, { signal })).json()) as FormSummaryDto;
}

export const createForm = async (input: Partial<FormInput>): Promise<FormDetailDto> =>
  one(await send("", { method: "POST", body: json(input) }));

export const saveForm = async (formId: string, input: FormInput): Promise<FormDetailDto> =>
  one(await send(`/${id(formId)}`, { method: "PUT", body: json(input) }));

const act = (action: "publish" | "close" | "reopen") => async (formId: string) =>
  one(await send(`/${id(formId)}/${action}`, { method: "POST" }));

export const publishForm = act("publish");
export const closeForm = act("close");
export const reopenForm = act("reopen");

export async function removeForm(formId: string): Promise<void> {
  await send(`/${id(formId)}`, { method: "DELETE" });
}

export async function syncRecipients(formId: string): Promise<{ added: number }> {
  return (await (await send(`/${id(formId)}/recipients/sync`, { method: "POST" })).json()) as {
    added: number;
  };
}

export async function eraseResponses(formId: string): Promise<{ erased: number }> {
  return (await (await send(`/${id(formId)}/erase`, { method: "POST" })).json()) as {
    erased: number;
  };
}

export const csvPath = (formId: string): string => `/v1/forms/${id(formId)}/responses.csv`;
