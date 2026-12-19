import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { getSessionUser } from "@/lib/auth/session";
import { ExperienceView } from "./_components/experience-view";

/** How the app looks for this person: light, dark, or whatever the device says. */
async function ExperiencePage() {
  const user = await getSessionUser();
  if (!user) redirect("/login");

  return <ExperienceView />;
}

export const Route = createFileRoute("/_workspace/settings/experience/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(ExperiencePage, { params }),
  component: PageOutput,
});
