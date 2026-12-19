import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";
import { getSessionUser } from "@/lib/auth/session";
import { SecuritySettings } from "./_components/security-settings";

async function SecurityPage() {
  const user = await getSessionUser();
  if (!user) redirect("/login");

  return (
    <SecuritySettings
      name={user.name}
      email={user.email}
      twoFactorEnabled={Boolean(user.twoFactorEnabled)}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/security/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(SecurityPage, { params }),
  component: PageOutput,
});
