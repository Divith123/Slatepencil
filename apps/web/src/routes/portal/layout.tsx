import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { loadLayout, PageOutput } from "@/lib/route/page";
import type { ReactNode } from "react";
import { redirect } from "@/lib/nav";

import { StaleTabGuard } from "@/routes/_components/layout/stale-tab-guard";
import { getSessionUser } from "@/lib/auth/session";
import { WorkspaceTerms } from "@/lib/institution/workspace-terms";
import { WorkspacesProvider } from "@/lib/workspace/list";
import { loadWorkspaces } from "@/lib/workspace/load";

/**
 * The portal belongs to parents. Anyone signed out goes to sign in, and everyone else who is not a
 * parent goes to the workspace they do belong to. The API enforces the same rule on every request;
 * this only keeps the wrong person from landing on a page that would be empty.
 */
async function PortalLayout({ children }: { children: ReactNode }) {
  const [user, access, institutions] = await Promise.all([
    getSessionUser(),
    loadAccess(),
    loadWorkspaces(),
  ]);
  if (!user) redirect("/login");
  if (access?.role !== "guardian") redirect("/dashboard");

  return (
    <WorkspacesProvider workspaces={institutions}>
      <WorkspaceTerms>
        {children}
        <StaleTabGuard />
      </WorkspaceTerms>
    </WorkspacesProvider>
  );
}

export const Route = createFileRoute("/portal")({
  loader: ({ params }) => loadLayout(PortalLayout, { params }),
  component: PageOutput,
});
