import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";

/** Pages for those who run the institution; everyone else goes back to the dashboard. */
export async function requireWorkspaceSettings(): Promise<void> {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "settings.workspace")) redirect("/dashboard");
}

/** Pages for those who decide who can get into the institution, keys and integrations among them. */
export async function requireSecuritySettings(): Promise<void> {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "settings.security")) redirect("/dashboard");
}

/**
 * What every record page under Settings starts with: the workspace is ready, and the record's id,
 * the tab asked for and the viewer's access are known. The page then checks what it needs.
 */
export interface RecordPageProps {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}

export async function readRecordRoute({ params, searchParams }: RecordPageProps) {
  const [, { id }, { tab }, access] = await Promise.all([
    requireReadyWorkspace(),
    params,
    searchParams,
    loadAccess(),
  ]);
  return { id, tab, access };
}
