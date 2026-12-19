import type { PortalFormDto, PortalFormItemDto } from "@/lib/domain/forms";
import type { PortalConversationDetailDto, PortalConversationDto } from "@/lib/domain/messages";
import type { PortalRequestDto } from "@/lib/domain/requests";
import { readFromApi } from "@/lib/api/read";
import type { Receipt } from "../../_workspace/fees/_lib/types";
import { scopeQuery } from "../../_workspace/report-cards/_lib/report-cards-api";
import type { ReportCard } from "../../_workspace/report-cards/_lib/types";
import type {
  AttendanceMonth,
  Me,
  Overview,
  ParentFees,
  ParentResults,
  ParentTimetable,
  PortalNotice,
} from "./types";

export const NOTICES_PAGE = 20;

const whole = <T>(payload: Record<string, unknown>) => payload as unknown as T;

/** The signed-in parent, or null when this account is not a parent of the school. */
export const loadMe = () => readFromApi<Me | null>("/v1/portal/me", whole<Me>, null);

export const loadOverview = () =>
  readFromApi<Overview | null>("/v1/portal/overview", whole<Overview>, null);

export const loadNotices = () =>
  readFromApi<{ notices: PortalNotice[]; total: number }>(
    `/v1/portal/notices?limit=${NOTICES_PAGE}`,
    (payload) => ({
      notices: (payload.notices as PortalNotice[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { notices: [], total: 0 },
  );

/** The requests this parent raised, newest first. */
export const loadRequests = () =>
  readFromApi<PortalRequestDto[]>(
    "/v1/portal/requests",
    (payload) => (payload.requests as PortalRequestDto[]) ?? [],
    [],
  );

/** The forms sent for this parent's children: what waits first, then what was answered. */
export const loadForms = () =>
  readFromApi<PortalFormItemDto[]>(
    "/v1/portal/forms",
    (payload) => (payload.forms as PortalFormItemDto[]) ?? [],
    [],
  );

export const loadForm = (formId: string, childId: string) =>
  readFromApi<PortalFormDto | null>(
    `/v1/portal/forms/${encodeURIComponent(formId)}/children/${encodeURIComponent(childId)}`,
    (payload) => (payload.form as PortalFormDto) ?? null,
    null,
  );

/** The conversations about this parent's children, the newest first. */
export const loadConversations = () =>
  readFromApi<PortalConversationDto[]>(
    "/v1/portal/messages",
    (payload) => (payload.conversations as PortalConversationDto[]) ?? [],
    [],
  );

export const loadConversation = (id: string) =>
  readFromApi<PortalConversationDetailDto | null>(
    `/v1/portal/messages/${encodeURIComponent(id)}`,
    (payload) => (payload.conversation as PortalConversationDetailDto) ?? null,
    null,
  );

const child = (id: string) => `/v1/portal/children/${encodeURIComponent(id)}`;

export const loadAttendance = (id: string, month?: string) =>
  readFromApi<AttendanceMonth | null>(
    `${child(id)}/attendance${month ? `?month=${encodeURIComponent(month)}` : ""}`,
    whole<AttendanceMonth>,
    null,
  );

export const loadFees = (id: string) =>
  readFromApi<ParentFees | null>(`${child(id)}/fees`, whole<ParentFees>, null);

export const loadResults = (id: string) =>
  readFromApi<ParentResults | null>(`${child(id)}/results`, whole<ParentResults>, null);

export const loadReportCard = (id: string, scope: { yearId: string; termId: string }) =>
  readFromApi<ReportCard | null>(
    `${child(id)}/report-card?${scopeQuery(scope)}`,
    whole<ReportCard>,
    null,
  );

export const loadTimetable = (id: string) =>
  readFromApi<ParentTimetable | null>(`${child(id)}/timetable`, whole<ParentTimetable>, null);

export const loadReceipt = (id: string) =>
  readFromApi<Receipt | null>(
    `/v1/portal/receipts/${encodeURIComponent(id)}`,
    (payload) => (payload.receipt as Receipt) ?? null,
    null,
  );
