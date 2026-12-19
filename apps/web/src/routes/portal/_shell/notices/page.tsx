import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { NoticesView } from "../../_components/notices/notices-view";
import { NOTICES_PAGE, loadNotices } from "../../_lib/load";

async function PortalNoticesPage() {
  return <NoticesView initial={await loadNotices()} pageSize={NOTICES_PAGE} />;
}

export const Route = createFileRoute("/portal/_shell/notices/")({
  loader: ({ params }) => loadPage(PortalNoticesPage, { params }),
  component: PageOutput,
});
