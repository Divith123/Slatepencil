import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { REQUEST_TYPES } from "@/lib/domain/requests";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadQueue } from "../requests/_lib/load";
import { MyTasksView } from "./_components/my-tasks-view";
import { loadApprovals, loadMyTasks } from "./_lib/load";

const PREVIEW = 5;

/** A person's tasks, and the requests waiting on them as a view across the request inbox. */
async function MyTasksPage() {
  // The readiness check only decides where to send the person; the data does not wait for it.
  // The queue is asked for alongside; without the permission the API refuses it and it is not shown.
  const [{ workspace }, initial, access, inbox, approvals] = await Promise.all([
    requireReadyWorkspace(),
    loadMyTasks(),
    loadAccess(),
    loadQueue("needs-me"),
    loadApprovals(),
  ]);
  const queue = access && canDo(access.permissions, "requests.view") ? inbox : null;
  // A confidential request is never previewed outside the inbox (SIDEBAR M31).
  const shown = queue?.requests.filter((request) => !REQUEST_TYPES[request.type].confidential);

  return (
    <MyTasksView
      initial={initial.tasks}
      today={initial.today}
      requests={shown ? { items: shown.slice(0, PREVIEW), total: shown.length } : null}
      approvals={approvals}
      currency={workspace.currency}
    />
  );
}

export const Route = createFileRoute("/_workspace/my-tasks/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(MyTasksPage, { params }),
  component: PageOutput,
});
