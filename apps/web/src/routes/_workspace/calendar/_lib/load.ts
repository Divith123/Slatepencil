import type { CalendarRangeDto } from "@/lib/domain/calendar";
import { readFromApi } from "@/lib/api/read";

/** One range of the calendar, read on the server as the page opens. */
export const loadRange = (from: string, to: string) =>
  readFromApi<CalendarRangeDto | null>(
    `/v1/calendar?from=${from}&to=${to}`,
    (payload) => payload as unknown as CalendarRangeDto,
    null,
  );
