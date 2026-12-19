import type { SyllabusDetailDto, SyllabusDto } from "@/lib/domain/curriculum";

import { readFromApi } from "@/lib/api/read";

export interface CurriculumYear {
  year: { id: string; name: string; locked: boolean } | null;
  years: { id: string; name: string; status: string }[];
  syllabi: (SyllabusDto & { mine: boolean })[];
  toPlan: { classId: string; className: string; subjectId: string; subjectName: string }[];
}

const NOTHING: CurriculumYear = { year: null, years: [], syllabi: [], toPlan: [] };

/** The syllabi of a year (the current one when none is asked for), drawn on the server. */
export const loadCurriculum = (yearId?: string) =>
  readFromApi<CurriculumYear>(
    `/v1/curriculum${yearId ? `?yearId=${encodeURIComponent(yearId)}` : ""}`,
    (payload) => ({ ...NOTHING, ...(payload as unknown as CurriculumYear) }),
    NOTHING,
  );

/** One syllabus as its page opens; null when it is not this institution's. */
export const loadSyllabus = (id: string) =>
  readFromApi<SyllabusDetailDto | null>(
    `/v1/curriculum/${encodeURIComponent(id)}`,
    (payload) => (payload.syllabus as SyllabusDetailDto) ?? null,
    null,
  );
