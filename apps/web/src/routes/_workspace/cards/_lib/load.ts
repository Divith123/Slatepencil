import { readFromApi } from "@/lib/api/read";
import type {
  CardEventDto,
  CredentialDto,
  ScanDto,
  ScansTodayDto,
  TemplateDto,
  ZoneDto,
} from "@/lib/domain/cards";

const FIRST_PAGE = 100;

export const loadCards = () =>
  readFromApi<{ cards: CredentialDto[]; total: number }>(
    `/v1/cards?limit=${FIRST_PAGE}`,
    (payload) => ({
      cards: (payload.cards as CredentialDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { cards: [], total: 0 },
  );

export const loadDoors = () =>
  readFromApi<ZoneDto[]>("/v1/scans/zones", (payload) => (payload.zones as ZoneDto[]) ?? [], []);

const EMPTY_TODAY: ScansTodayDto = { day: "", granted: 0, denied: 0, withdrawn: 0 };

export const loadScansToday = () =>
  readFromApi<ScansTodayDto>(
    "/v1/scans/today",
    (payload) => payload as unknown as ScansTodayDto,
    EMPTY_TODAY,
  );

export const loadScans = () =>
  readFromApi<{ day: string; scans: ScanDto[]; total: number }>(
    `/v1/scans?limit=${FIRST_PAGE}`,
    (payload) => ({
      day: String(payload.day ?? ""),
      scans: (payload.scans as ScanDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { day: "", scans: [], total: 0 },
  );

export const loadTemplates = () =>
  readFromApi<TemplateDto[]>(
    "/v1/cards/templates",
    (payload) => (payload.templates as TemplateDto[]) ?? [],
    [],
  );

export const loadZones = () =>
  readFromApi<ZoneDto[]>("/v1/cards/zones", (payload) => (payload.zones as ZoneDto[]) ?? [], []);

export const loadLog = () =>
  readFromApi<{ events: CardEventDto[]; total: number }>(
    "/v1/cards/log?limit=50",
    (payload) => ({
      events: (payload.events as CardEventDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { events: [], total: 0 },
  );
