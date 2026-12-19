import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";
import { getSessionUser } from "@/lib/auth/session";
import { getWorkspace } from "@/lib/workspace/current";
import { OnboardingFlow } from "./_components/onboarding-flow";

async function OnboardingPage() {
  // Asked together: the API answers a signed-out request with nothing, so no read is wasted.
  const [user, workspace] = await Promise.all([getSessionUser(), getWorkspace()]);
  if (!user) redirect("/login");

  // Onboarding runs once. A saved workspace means it was finished, so the wizard is closed for
  // good and the person goes on to wherever they were headed.
  if (workspace) redirect(workspace.setupSource ? "/dashboard" : "/setup");

  return <OnboardingFlow userId={user.id} />;
}

export const Route = createFileRoute("/onboarding/")({
  head: () => ({ meta: [{ title: "Onboarding - Slatepencil" }] }),
  loader: ({ params }) => loadPage(OnboardingPage, { params }),
  component: PageOutput,
});
