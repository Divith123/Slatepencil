import { QueryClient } from "@tanstack/react-query";

/* Server reads are cached for the screen's sake, never trusted as the record: a cached answer is
   shown with when it was read, and the encrypted store (src/data) is what survives offline. */
export const queryClient = new QueryClient({
  defaultOptions: { queries: { staleTime: 30_000, retry: 1, refetchOnReconnect: true } },
});
