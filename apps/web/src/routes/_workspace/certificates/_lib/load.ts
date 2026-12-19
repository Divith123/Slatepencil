import type {
  CertificateDto,
  CertificatePaperDto,
  CertificateTemplateDto,
} from "@/lib/domain/certificates";
import type { RequestDetailDto } from "@/lib/domain/requests";

import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE, type CertificateCounts } from "./certificates-api";

/** The first page of the register, drawn on the server so it is there at once. */
export const loadRegister = () =>
  readFromApi<{ certificates: CertificateDto[]; total: number }>(
    `/v1/certificates?limit=${PAGE_SIZE}`,
    (payload) => ({
      certificates: (payload.certificates as CertificateDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { certificates: [], total: 0 },
  );

export const loadCounts = () =>
  readFromApi<CertificateCounts>(
    "/v1/certificates/counts",
    (payload) => ({
      drafts: Number(payload.drafts) || 0,
      issuedThisYear: Number(payload.issuedThisYear) || 0,
      revoked: Number(payload.revoked) || 0,
    }),
    { drafts: 0, issuedThisYear: 0, revoked: 0 },
  );

/** Templates in use, to prepare from; with `archived`, every one, for the settings page. */
export const loadTemplates = (archived = false) =>
  readFromApi<CertificateTemplateDto[]>(
    `/v1/certificate-templates${archived ? "?archived=1" : ""}`,
    (payload) => (payload.templates as CertificateTemplateDto[]) ?? [],
    [],
  );

/** The request a certificate is being prepared for, when the page was opened from one. */
export const loadRequest = (id: string) =>
  readFromApi<RequestDetailDto | null>(
    `/v1/requests/${encodeURIComponent(id)}`,
    (payload) => (payload.request as RequestDetailDto) ?? null,
    null,
  );

/** A certificate with its letterhead, for its printed page; null when it is not this institution's. */
export const loadPaper = (id: string) =>
  readFromApi<CertificatePaperDto | null>(
    `/v1/certificates/${encodeURIComponent(id)}/paper`,
    (payload) => (payload.certificate ? (payload as unknown as CertificatePaperDto) : null),
    null,
  );
