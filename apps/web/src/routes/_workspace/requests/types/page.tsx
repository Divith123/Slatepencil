import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { TypesView } from "../_components/types-view";

/** The routing table of requests: who decides each type, how soon, and how it ends. */
function RequestTypesPage() {
  return <TypesView />;
}

export const Route = createFileRoute("/_workspace/requests/types/")({
  ...workspaceScreen,
  component: RequestTypesPage,
});
