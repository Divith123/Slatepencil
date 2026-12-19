import { useQuery } from "@tanstack/react-query";

import { fetchJson } from "@/session/api";

import { measuresOf, toTodayTask, type ApiTask, type TodayData } from "./model";

async function read<T>(path: string): Promise<T | null> {
  const response = await fetchJson(path);
  return response.ok ? ((await response.json()) as T) : null;
}

/** What Today shows: the person's tasks, and the day's figures for the modules they may see. */
export function useToday() {
  return useQuery({
    queryKey: ["today"],
    queryFn: async (): Promise<TodayData> => {
      const [tasks, fees, attendance] = await Promise.all([
        read<{ tasks: ApiTask[]; today: string }>("/v1/tasks"),
        read<{ charged: number; collected: number }>("/v1/fees/summary"),
        read<{ rows: { students: number; marked: number }[] }>("/v1/attendance/overview"),
      ]);
      return {
        today: tasks?.today ?? new Date().toISOString().slice(0, 10),
        readAt: new Date(),
        ...measuresOf(fees, attendance),
        tasks: (tasks?.tasks ?? []).map(toTodayTask),
        deadlines: [],
      };
    },
  });
}
