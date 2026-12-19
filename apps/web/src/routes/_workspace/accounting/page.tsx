import { loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { AccountingView } from "./_components/accounting-view";
import { loadAccountingSummary, loadJournal } from "./_lib/load";

async function AccountingPage() {
  const [access, summary, journal] = await Promise.all([
    loadAccess(),
    loadAccountingSummary(),
    loadJournal(),
  ]);
  if (!access) redirect("/dashboard");

  return <AccountingView summary={summary} initial={journal} />;
}

export const Route = createFileRoute("/_workspace/accounting/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(AccountingPage, { params }),
  component: PageOutput,
});
