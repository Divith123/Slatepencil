import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound, redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadPaper } from "../../_workspace/certificates/_lib/load";
import { CertificateSheet } from "../_components/certificate-sheet";

/** A certificate on its own page, set out to print. */
async function CertificatePage({ params }: { params: Promise<{ id: string }> }) {
  const [, access, { id }] = await Promise.all([requireReadyWorkspace(), loadAccess(), params]);
  if (!access || !canDo(access.permissions, "certificates.view")) redirect("/dashboard");

  const paper = await loadPaper(id);
  if (!paper) notFound();

  return <CertificateSheet paper={paper} />;
}

export const Route = createFileRoute("/certificate/$id/")({
  loader: ({ params }) => loadPage(CertificatePage, { params }),
  component: PageOutput,
});
