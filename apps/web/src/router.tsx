import { createRouter } from "@tanstack/react-router";

import { parseSearch, stringifySearch } from "@/lib/api/search";
import { queryClient } from "@/lib/query";
import { NotFound } from "@/routes/_components/layout/states/not-found";
import { RootError } from "@/routes/_components/layout/states/root-error";

import { routeTree } from "./routeTree.gen";

export const router = createRouter({
  routeTree,
  context: { queryClient },
  parseSearch,
  stringifySearch,
  defaultPreload: "intent",
  defaultPreloadStaleTime: 0,
  scrollRestoration: true,
  defaultNotFoundComponent: NotFound,
  defaultErrorComponent: ({ error, reset }) => (
    <RootError
      error={error}
      retry={() => {
        reset();
        void router.invalidate();
      }}
    />
  ),
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
