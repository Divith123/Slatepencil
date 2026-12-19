import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadTemplates } from "../../certificates/_lib/load";
import { requireWorkspaceSettings } from "../_lib/route";
import { TemplatesView } from "./_components/templates-view";

/** The wording, numbering and signatory of each certificate. Only those who run the institution. */
async function CertificateTemplatesPage() {
  const [, , templates] = await Promise.all([
    requireReadyWorkspace(),
    requireWorkspaceSettings(),
    loadTemplates(true),
  ]);

  return <TemplatesView templates={templates} />;
}

export const Route = createFileRoute("/_workspace/settings/certificates/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CertificateTemplatesPage, { params }),
  component: PageOutput,
});
