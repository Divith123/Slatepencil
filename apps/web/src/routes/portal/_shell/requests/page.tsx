import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { RequestsView } from "../../_components/requests/requests-view";
import { loadRequests } from "../../_lib/load";

/** The parent's requests to the school: leave, certificates, questions and complaints. */
async function PortalRequestsPage() {
  return <RequestsView initial={await loadRequests()} />;
}

export const Route = createFileRoute("/portal/_shell/requests/")({
  loader: ({ params }) => loadPage(PortalRequestsPage, { params }),
  component: PageOutput,
});
