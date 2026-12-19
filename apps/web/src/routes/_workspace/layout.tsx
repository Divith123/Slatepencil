import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute, Outlet } from "@tanstack/react-router";

import { ApiUnavailableError } from "@/lib/api/client";
import { AccessProvider } from "@/lib/auth/access";
import { getSessionUser } from "@/lib/auth/session";
import { WorkspaceTerms } from "@/lib/institution/workspace-terms";
import { redirect } from "@/lib/nav";
import { getWorkspace, getWorkspaceLogo } from "@/lib/workspace/current";
import { WorkspacesProvider } from "@/lib/workspace/list";
import { loadWorkspaces } from "@/lib/workspace/load";
import { StaleTabGuard } from "@/routes/_components/layout/stale-tab-guard";

import { DashboardShell } from "./_components/dashboard-shell";
import WorkspaceError, { WorkspaceUnavailable } from "./error";

/**
 * The app shell, rendered once for every workspace screen. Keeping it in a layout means the
 * navigation drawer survives navigation, so its tabs and content can animate between screens.
 * Each screen still decides for itself whether the workspace is ready for it.
 */
export const Route = createFileRoute("/_workspace")({
  loader: async () => {
    // The data loads start with the session check, not after it: each of them is checked by the API
    // against the same cookie, so a signed-out visitor only costs a few answers nobody reads.
    const userRequest = getSessionUser();
    const dataRequest = Promise.all([getWorkspace(), loadAccess(), loadWorkspaces()]);
    // If we redirect below, nothing awaits this promise; a failure there must not surface as unhandled.
    dataRequest.catch(() => undefined);

    const user = await userRequest;
    if (!user) redirect("/login");

    const [workspace, access, institutions] = await dataRequest;
    // A parent has a portal of their own; none of the school's staff screens are theirs.
    if (access?.role === "guardian") redirect("/portal");

    return { user, workspace, access, institutions };
  },
  component: WorkspaceLayout,
  errorComponent: ({ error, reset }) =>
    error instanceof ApiUnavailableError ? (
      <WorkspaceUnavailable />
    ) : (
      <WorkspaceError error={error} retry={reset} />
    ),
});

function WorkspaceLayout() {
  const { user, workspace, access, institutions } = Route.useLoaderData();
  return (
    <AccessProvider permissions={access?.permissions ?? []} role={access?.role ?? ""}>
      <WorkspacesProvider workspaces={institutions}>
        <WorkspaceTerms>
          <DashboardShell
            user={{ id: user.id, name: user.name, email: user.email, image: user.image }}
            workspaceName={workspace?.name}
            logoUrl={workspace ? getWorkspaceLogo(workspace) : null}
          >
            <Outlet />
          </DashboardShell>
          <StaleTabGuard />
        </WorkspaceTerms>
      </WorkspacesProvider>
    </AccessProvider>
  );
}
