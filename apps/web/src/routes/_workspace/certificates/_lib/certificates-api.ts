import type {
  CertificateDetailDto,
  CertificateDto,
  CertificateKind,
  CertificateTemplateDetailDto,
} from "@/lib/domain/certificates";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";

const send = apiArea("/v1/certificates", "The certificates could not be reached.");
const sendTemplates = apiArea(
  "/v1/certificate-templates",
  "The certificate templates could not be reached.",
);

export const PAGE_SIZE = 100;

/** The view bar's search and filters; an empty filter is every status or kind. */
export type CertificateQuery = {
  q: string;
  status: string;
  kind: string;
};

export interface CertificateCounts {
  drafts: number;
  issuedThisYear: number;
  revoked: number;
}

export interface PreparePayload {
  templateId: string;
  studentId: string;
  requestId?: string;
  purpose: string;
  remarks: string;
}

export interface TemplatePayload {
  name: string;
  prefix: string;
  title: string;
  body: string;
  signatoryName: string;
  signatoryTitle: string;
}

export async function fetchCertificates(
  query: CertificateQuery,
  offset: number,
  signal: AbortSignal,
): Promise<Page<CertificateDto>> {
  const response = await send(`?${pageQuery(query, PAGE_SIZE, offset)}`, { signal });
  const page = (await response.json()) as { certificates: CertificateDto[]; total: number };
  return { items: page.certificates, total: page.total };
}

export async function fetchCounts(): Promise<CertificateCounts> {
  return (await (await send("/counts")).json()) as CertificateCounts;
}

async function one(response: Response): Promise<CertificateDetailDto> {
  return ((await response.json()) as { certificate: CertificateDetailDto }).certificate;
}

export const fetchCertificate = async (id: string, signal?: AbortSignal) =>
  one(await send(`/${id}`, { signal }));

export const prepareCertificate = async (payload: PreparePayload) =>
  one(await send("", { method: "POST", body: JSON.stringify(payload) }));

export const changeDraft = async (id: string, changes: { purpose?: string; remarks?: string }) =>
  one(await send(`/${id}`, { method: "PATCH", body: JSON.stringify(changes) }));

export const issueCertificate = async (id: string) =>
  one(await send(`/${id}/issue`, { method: "POST" }));

export const revokeCertificate = async (id: string, reason: string) =>
  one(await send(`/${id}/revoke`, { method: "POST", body: JSON.stringify({ reason }) }));

export const reissueCertificate = async (id: string) =>
  one(await send(`/${id}/reissue`, { method: "POST" }));

export async function discardDraft(id: string): Promise<void> {
  await send(`/${id}`, { method: "DELETE" });
}

async function template(response: Response): Promise<CertificateTemplateDetailDto> {
  return ((await response.json()) as { template: CertificateTemplateDetailDto }).template;
}

export const fetchTemplate = async (id: string, signal?: AbortSignal) =>
  template(await sendTemplates(`/${id}`, { signal }));

export const createTemplate = async (payload: TemplatePayload & { kind: CertificateKind }) =>
  template(await sendTemplates("", { method: "POST", body: JSON.stringify(payload) }));

export const updateTemplate = async (id: string, payload: TemplatePayload) =>
  template(await sendTemplates(`/${id}`, { method: "PATCH", body: JSON.stringify(payload) }));

export const archiveTemplate = async (id: string, archived: boolean) =>
  template(
    await sendTemplates(`/${id}/archive`, { method: "POST", body: JSON.stringify({ archived }) }),
  );
