import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";
import { getSessionUser } from "@/lib/auth/session";
import { OnboardingFlow } from "../../onboarding/_components/onboarding-flow";

/** The same questions as the first setup, for an institution the account adds later. */
async function NewWorkspacePage() {
  const user = await getSessionUser();
  if (!user) redirect("/login");

  return <OnboardingFlow mode="add" userId={user.id} />;
}

export const Route = createFileRoute("/workspaces/new/")({
  head: () => ({ meta: [{ title: "Add an institution - Slatepencil" }] }),
  loader: ({ params }) => loadPage(NewWorkspacePage, { params }),
  component: PageOutput,
});
