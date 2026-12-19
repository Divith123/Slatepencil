import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { CertificatesView, type Panel } from "./_components/certificates-view";
import { loadCounts, loadRegister, loadRequest, loadTemplates } from "./_lib/load";

/**
 * The certificate register. Opened from a request (`?request=`) or a record (`?student=`), it
 * starts on a new draft for it; with `?open=`, on that certificate.
 */
async function CertificatesPage({
  searchParams,
}: {
  searchParams: Promise<{ request?: string; student?: string; open?: string }>;
}) {
  const [, access, register, counts, templates, asked] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    loadRegister(),
    loadCounts(),
    loadTemplates(),
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "certificates.view")) redirect("/dashboard");
  const may = (permission: string) => canDo(access.permissions, permission);

  const request = asked.request ? await loadRequest(asked.request) : null;
  const initialPanel: Panel | null = request
    ? { kind: "new", requestId: request.id, studentId: request.student?.id ?? null }
    : asked.student
      ? { kind: "new", requestId: null, studentId: asked.student }
      : asked.open
        ? { kind: "certificate", id: asked.open }
        : null;

  return (
    <CertificatesView
      initial={register}
      counts={counts}
      templates={templates}
      request={request}
      initialPanel={
        may("certificates.edit") || initialPanel?.kind === "certificate" ? initialPanel : null
      }
      canPrepare={may("certificates.edit")}
      canManageTemplates={may("settings.workspace")}
    />
  );
}

export const Route = createFileRoute("/_workspace/certificates/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(CertificatesPage, { params, search: deps }),
  component: PageOutput,
});
