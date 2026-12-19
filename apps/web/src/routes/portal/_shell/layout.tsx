import { createFileRoute } from "@tanstack/react-router";
import { loadLayout, PageOutput } from "@/lib/route/page";
import type { ReactNode } from "react";
import { redirect } from "@/lib/nav";

import { PortalShell } from "../_components/shell/portal-shell";
import { loadMe } from "../_lib/load";

/** The frame of the portal, drawn once so the navigation stays put while the page changes. */
async function PortalShellLayout({ children }: { children: ReactNode }) {
  const me = await loadMe();
  if (!me) redirect("/dashboard");

  return <PortalShell me={me}>{children}</PortalShell>;
}

export const Route = createFileRoute("/portal/_shell")({
  loader: ({ params }) => loadLayout(PortalShellLayout, { params }),
  component: PageOutput,
});
