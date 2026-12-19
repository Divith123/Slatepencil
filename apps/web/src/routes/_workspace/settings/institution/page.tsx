import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { InstitutionSettings } from "./_components/institution-settings";

/** The institution's own details. Only the one who founded it may change them or delete it. */
async function InstitutionPage() {
  const [{ workspace }, access] = await Promise.all([requireReadyWorkspace(), loadAccess()]);
  if (access?.role !== "owner") redirect("/dashboard");

  return <InstitutionSettings saved={workspace} />;
}

export const Route = createFileRoute("/_workspace/settings/institution/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(InstitutionPage, { params }),
  component: PageOutput,
});
