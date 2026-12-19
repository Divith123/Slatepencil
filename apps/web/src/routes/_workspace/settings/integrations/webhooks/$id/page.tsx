import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { requireSecuritySettings } from "../../../_lib/route";
import { HookPage } from "../../_components/webhooks/hook-page";
import { loadDeliveries, loadOverview, loadWebhook } from "../../_lib/load";
import { loadMembers } from "@/lib/directory/members";

/** One webhook, for those who decide who can get into the institution. */
async function WebhookPage({ params }: { params: Promise<{ id: string }> }) {
  const [, , { id }, members, access, overview] = await Promise.all([
    requireReadyWorkspace(),
    requireSecuritySettings(),
    params,
    loadMembers(),
    loadAccess(),
    loadOverview(),
  ]);
  const [hook, sent] = await Promise.all([loadWebhook(id), loadDeliveries(id)]);
  if (!hook) notFound();

  return (
    <HookPage
      initial={hook}
      deliveries={sent.deliveries}
      total={sent.total}
      members={members}
      me={access?.memberId ?? ""}
      allowInsecure={overview.allowInsecure}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/integrations/webhooks/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(WebhookPage, { params }),
  component: PageOutput,
});
