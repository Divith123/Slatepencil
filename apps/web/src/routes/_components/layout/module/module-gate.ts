import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";
import { requireReadyWorkspace } from "@/lib/workspace/gate";

/**
 * Checks that the person may be in the module and sends them back to the dashboard if not. It runs in
 * the module layout's loader, beside the page's own: the page starts loading at once instead of waiting
 * for this check (the API refuses a module's data to anyone without the permission, so the page has
 * nothing of theirs to show in the meantime). The answer is shared with the page's own check.
 */
export async function requireModule(permission: string): Promise<null> {
  const [, access] = await Promise.all([requireReadyWorkspace(), loadAccess()]);
  if (!access || !canDo(access.permissions, permission)) redirect("/dashboard");
  return null;
}
