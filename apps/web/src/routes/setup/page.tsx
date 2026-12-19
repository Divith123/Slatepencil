import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";
import { getSessionUser } from "@/lib/auth/session";
import { getWorkspace } from "@/lib/workspace/current";
import { WorkspaceTerms } from "@/lib/institution/workspace-terms";
import { SetupChoices } from "./_components/setup-choices";
import { SetupShell } from "./_components/setup-shell";

/**
 * The first screen after onboarding: the school already exists somewhere, so
 * the product asks what situation the admin is in before showing any screen
 * that assumes structure. Chosen once, it never shows again.
 */
async function SetupPage() {
  const [user, workspace] = await Promise.all([getSessionUser(), getWorkspace()]);
  if (!user) redirect("/login");
  if (!workspace) redirect("/onboarding");
  if (workspace.setupSource) redirect("/dashboard");

  return (
    <SetupShell>
      <WorkspaceTerms>
        <SetupChoices name={workspace.name} />
      </WorkspaceTerms>
    </SetupShell>
  );
}

export const Route = createFileRoute("/setup/")({
  loader: ({ params }) => loadPage(SetupPage, { params }),
  component: PageOutput,
});
