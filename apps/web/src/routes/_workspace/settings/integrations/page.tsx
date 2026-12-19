import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { requireSecuritySettings } from "../_lib/route";
import { IntegrationsView } from "./_components/integrations-view";
import { loadAudit, loadClients, loadOverview, loadWebhooks } from "./_lib/load";
import { loadMembers } from "@/lib/directory/members";

/** The keys and webhooks other systems use. Only those who decide who can get into the institution. */
async function IntegrationsPage({ searchParams }: { searchParams: Promise<{ tab?: string }> }) {
  const [, , overview, clients, hooks, audit, members, access, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    requireSecuritySettings(),
    loadOverview(),
    loadClients(),
    loadWebhooks(),
    loadAudit(),
    loadMembers(),
    loadAccess(),
    searchParams,
  ]);
  return (
    <IntegrationsView
      overview={overview}
      clients={clients}
      hooks={hooks}
      audit={audit}
      members={members}
      me={access?.memberId ?? ""}
      initialTab={tab}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/integrations/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(IntegrationsPage, { params, search: deps }),
  component: PageOutput,
});
