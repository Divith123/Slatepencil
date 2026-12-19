import { queryClient } from "@/lib/query";

import { getFromApi } from "./client";

/**
 * Reads one JSON resource for the signed-in person: `pick` takes the part the screen needs from the
 * payload, and `fallback` stands in when the API refuses the read. Connection and server failures
 * propagate to the route's error screen. Reads of one address that are in flight together share one
 * request, so a layout and its page asking for the same thing cost one call.
 */
export async function readFromApi<T>(
  path: string,
  pick: (payload: Record<string, unknown>) => T,
  fallback: T,
): Promise<T> {
  const payload = await queryClient.fetchQuery({
    queryKey: ["api", path],
    queryFn: async () =>
      (await getFromApi<unknown>(path, (body) => body ?? {}, undefined)) ?? NOT_ANSWERED,
    staleTime: 0,
  });
  if (payload === NOT_ANSWERED) return fallback;
  return pick(payload as Record<string, unknown>) ?? fallback;
}

/** What a refused read is stored as: a query may not resolve to `undefined`. */
const NOT_ANSWERED = Symbol("not-answered");

/** Forgets every stored answer, so the next read goes to the API. */
export function clearReads(): void {
  queryClient.removeQueries({ queryKey: ["api"] });
}
