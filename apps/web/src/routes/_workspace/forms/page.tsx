import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { FormsView } from "./_components/list/forms-view";
import { loadForms, openModule } from "./_lib/load";

/** The forms, surveys, polls and consent requests, with how many answers each is waiting for. */
async function FormsPage() {
  const [access, initial] = await Promise.all([openModule(), loadForms()]);
  return <FormsView initial={initial} canEdit={access.canEdit} />;
}

export const Route = createFileRoute("/_workspace/forms/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(FormsPage, { params }),
  component: PageOutput,
});
