import type {
  CalendarAudience,
  CalendarEntryDto,
  CalendarEntryType,
  CalendarRangeDto,
} from "@/lib/domain/calendar";
import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/calendar", "Something went wrong. Try again.");

export async function fetchRange(
  from: string,
  to: string,
  signal?: AbortSignal,
): Promise<CalendarRangeDto> {
  const response = await send(`?from=${from}&to=${to}`, { signal });
  return (await response.json()) as CalendarRangeDto;
}

export interface EntryInput {
  title: string;
  type: CalendarEntryType;
  startDate: string;
  endDate: string;
  startTime: string | null;
  endTime: string | null;
  location: string;
  audience: CalendarAudience;
  description: string;
}

const readEntry = async (response: Response) =>
  ((await response.json()) as { entry: CalendarEntryDto }).entry;

export async function fetchEntry(id: string): Promise<CalendarEntryDto> {
  return readEntry(await send(`/entries/${id}`));
}

export async function createEntry(input: EntryInput): Promise<CalendarEntryDto> {
  return readEntry(await send("/entries", { method: "POST", body: JSON.stringify(input) }));
}

export async function updateEntry(id: string, input: EntryInput): Promise<CalendarEntryDto> {
  return readEntry(await send(`/entries/${id}`, { method: "PATCH", body: JSON.stringify(input) }));
}

export async function removeEntry(id: string): Promise<void> {
  await send(`/entries/${id}`, { method: "DELETE" });
}
