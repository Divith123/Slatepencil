import { apiArea, queryText as query } from "@/lib/api/client";
import type { TimeWindow } from "@/lib/domain/calendar";
import type {
  CardAccent,
  CardEventDto,
  CardEventKind,
  CardState,
  CredentialDto,
  HolderDto,
  HolderKind,
  PrintCardDto,
  RevokeReason,
  ScanDto,
  ScanResultDto,
  ScansTodayDto,
  TemplateDto,
  ZoneDefault,
  ZoneDto,
} from "@/lib/domain/cards";

const cards = apiArea("/v1/cards", "The cards could not be reached.");
const scans = apiArea("/v1/scans", "The scanner could not be reached.");

const send = (method: "POST" | "PUT", body: unknown): RequestInit => ({
  method,
  body: JSON.stringify(body),
});
const id = encodeURIComponent;
const read = async <T>(reply: Response): Promise<T> => (await reply.json()) as T;

export interface CardsPage {
  cards: CredentialDto[];
  total: number;
}

export async function fetchCards(
  filters: { q?: string; state?: CardState | ""; holder?: HolderKind | "" },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<CardsPage> {
  return read(await cards(`${query({ ...filters, offset, limit })}`, signal && { signal }));
}

export async function findHolders(q: string, signal?: AbortSignal): Promise<HolderDto[]> {
  const reply = await cards(`/holders${query({ q: q.trim() })}`, { signal });
  return (await read<{ holders: HolderDto[] }>(reply)).holders;
}

export interface IssuePayload {
  holderKind: HolderKind;
  holderId: string;
  templateId: string;
  validFrom?: string;
  zoneIds?: string[];
}

export const issueCard = async (payload: IssuePayload) =>
  read<CredentialDto>(await cards("", send("POST", payload)));

export const replaceCard = async (
  cardId: string,
  payload: { reason: RevokeReason; note?: string },
) => read<CredentialDto>(await cards(`/${id(cardId)}/replace`, send("POST", payload)));

export const withdrawCard = async (
  cardId: string,
  payload: { reason: RevokeReason; note?: string },
) => read<CredentialDto>(await cards(`/${id(cardId)}/withdraw`, send("POST", payload)));

export interface AccessPayload extends Partial<{
  [K in keyof TimeWindow]: NonNullable<TimeWindow[K]>;
}> {
  zoneId: string;
}

export const setAccess = async (cardId: string, zones: AccessPayload[]) =>
  read<CredentialDto>(await cards(`/${id(cardId)}/access`, send("PUT", { zones })));

export async function printCards(ids: string[]): Promise<PrintCardDto[]> {
  return (await read<{ cards: PrintCardDto[] }>(await cards("/print", send("POST", { ids }))))
    .cards;
}

export async function fetchTemplates(
  retired: boolean,
  signal?: AbortSignal,
): Promise<TemplateDto[]> {
  const reply = await cards(`/templates${query({ retired: retired ? "true" : undefined })}`, {
    signal,
  });
  return (await read<{ templates: TemplateDto[] }>(reply)).templates;
}

export interface TemplatePayload {
  name: string;
  holder: HolderKind;
  validMonths: number;
  footer?: string;
  accent: CardAccent;
}

export const addTemplate = async (payload: TemplatePayload) =>
  read<TemplateDto>(await cards("/templates", send("POST", payload)));
export const saveTemplate = async (templateId: string, payload: TemplatePayload) =>
  read<TemplateDto>(await cards(`/templates/${id(templateId)}`, send("PUT", payload)));
export const setTemplateRetired = async (templateId: string, retired: boolean) =>
  read<TemplateDto>(
    await cards(`/templates/${id(templateId)}/${retired ? "retire" : "restore"}`, send("POST", {})),
  );

export async function fetchZones(retired: boolean, signal?: AbortSignal): Promise<ZoneDto[]> {
  const reply = await cards(`/zones${query({ retired: retired ? "true" : undefined })}`, {
    signal,
  });
  return (await read<{ zones: ZoneDto[] }>(reply)).zones;
}

export interface ZonePayload {
  name: string;
  defaultFor: ZoneDefault;
  open: boolean;
}

export const addZone = async (payload: ZonePayload) =>
  read<ZoneDto>(await cards("/zones", send("POST", payload)));
export const saveZone = async (zoneId: string, payload: ZonePayload) =>
  read<ZoneDto>(await cards(`/zones/${id(zoneId)}`, send("PUT", payload)));
export const setZoneRetired = async (zoneId: string, retired: boolean) =>
  read<ZoneDto>(
    await cards(`/zones/${id(zoneId)}/${retired ? "retire" : "restore"}`, send("POST", {})),
  );

export async function fetchLog(
  kind: CardEventKind | "",
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ events: CardEventDto[]; total: number }> {
  return read(await cards(`/log${query({ kind, offset, limit })}`, signal && { signal }));
}

/* --------------------------------------------------------------------------------- the doors */

export const verifyCard = async (payload: { code: string; zoneId: string }) =>
  read<ScanResultDto>(await scans("/verify", send("POST", payload)));

export const fetchScansToday = async (signal?: AbortSignal) =>
  read<ScansTodayDto>(await scans("/today", signal && { signal }));

export async function fetchScans(
  filters: { day?: string; granted?: "true" | "false" | ""; zoneId?: string },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ day: string; scans: ScanDto[]; total: number }> {
  return read(await scans(`${query({ ...filters, offset, limit })}`, signal && { signal }));
}
