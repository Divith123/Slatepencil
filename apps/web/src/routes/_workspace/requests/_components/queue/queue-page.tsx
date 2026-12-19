import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import { loadCounts, loadQueue } from "../../_lib/load";
import type { Queue } from "../../_lib/requests-api";
import { RequestsView } from "./requests-view";

/** One queue of the desk, read with the counts above it. */
export async function loadQueuePage(queue: Queue) {
  const [access, page, counts] = await Promise.all([loadAccess(), loadQueue(queue), loadCounts()]);
  if (!access || !canDo(access.permissions, "requests.view")) redirect("/dashboard");
  return {
    queue,
    page,
    counts,
    canWrite: canDo(access.permissions, "requests.edit"),
    canPrepareCertificates: canDo(access.permissions, "certificates.edit"),
  };
}

export function QueuePage({ data }: { data: Awaited<ReturnType<typeof loadQueuePage>> }) {
  return (
    <RequestsView
      queue={data.queue}
      initial={data.page}
      counts={data.counts}
      canWrite={data.canWrite}
      canPrepareCertificates={data.canPrepareCertificates}
    />
  );
}
