import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";

import { MobileToday } from "../_components/navigation/mobile-today";
import { loadMyTasks } from "../my-tasks/_lib/load";

/**
 * On a phone the navigation is a page of its own, with the person's Today above it. The shell
 * draws the page and this fills its top; wider screens are sent on to the dashboard.
 */
async function HomePage() {
  const [, mine] = await Promise.all([requireReadyWorkspace(), loadMyTasks()]);

  return <MobileToday tasks={mine.tasks} today={mine.today} />;
}

export const Route = createFileRoute("/_workspace/home/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HomePage, { params }),
  component: PageOutput,
});
