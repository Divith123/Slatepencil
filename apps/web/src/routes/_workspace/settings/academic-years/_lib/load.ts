import { readFromApi } from "@/lib/api/read";
import type { AcademicYear, RolloverSetup, YearDetail, YearSuggestion } from "./types";

export const loadYears = () =>
  readFromApi<AcademicYear[]>(
    "/v1/academic-years",
    (payload) => (payload.years as AcademicYear[]) ?? [],
    [],
  );

export const loadSuggestion = () =>
  readFromApi<YearSuggestion | null>(
    "/v1/academic-years/suggestion",
    (payload) => payload as unknown as YearSuggestion,
    null,
  );

export const loadYear = (id: string) =>
  readFromApi<YearDetail | null>(
    `/v1/academic-years/${encodeURIComponent(id)}`,
    (payload) => (payload.year as YearDetail) ?? null,
    null,
  );

export const loadSetup = () =>
  readFromApi<RolloverSetup | null>(
    "/v1/rollover",
    (payload) => payload as unknown as RolloverSetup,
    null,
  );
