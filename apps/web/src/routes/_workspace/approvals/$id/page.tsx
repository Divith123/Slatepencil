import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { ApprovalPage } from "../_components/approval-page";
import { loadApproval } from "../_lib/load";
import { loadMembers } from "@/lib/directory/members";

/** One request for approval on a page of its own: what was asked, who decides, and what happened. */
async function ApprovalRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const [{ workspace }, { id }, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    params,
    searchParams,
  ]);
  const approval = await loadApproval(id);
  if (!approval) notFound();
  const members = approval.can.reassign ? await loadMembers() : [];

  return (
    <ApprovalPage
      initial={approval}
      members={members}
      currency={workspace.currency}
      initialTab={tab}
    />
  );
}

export const Route = createFileRoute("/_workspace/approvals/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ApprovalRoute, { params, search: deps }),
  component: PageOutput,
});
