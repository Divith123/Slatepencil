import type { QueryClient } from "@tanstack/react-query";
import { Outlet, createRootRouteWithContext } from "@tanstack/react-router";

import { ThemeProvider } from "@/lib/ui/theme-provider";
import { RouteLoader } from "@/routes/_components/layout/states/route-loader";

export const Route = createRootRouteWithContext<{ queryClient: QueryClient }>()({
  component: () => (
    <ThemeProvider>
      <Outlet />
      <RouteLoader />
    </ThemeProvider>
  ),
});
