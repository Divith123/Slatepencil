import { QueryClient } from "@tanstack/react-query";

/* Server state lives here. Nothing is treated as fresh: a screen asks again when it opens, and what
   a mutation changed is read again through the router's invalidation. Queries are keyed by the
   institution a tab shows, so a switch of institution never reuses another one's answers. */
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: { staleTime: 0, gcTime: 5 * 60_000, retry: false, refetchOnWindowFocus: false },
  },
});
