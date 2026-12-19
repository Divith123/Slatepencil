import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { AwardsView } from "./_components/awards/awards-view";
import { CurrencyProvider } from "@/lib/format/currency-context";
import { loadAwards, loadSchemes, openModule } from "./_lib/load";

/** Applications for scholarships, with what waits for a decision and what is in force. */
async function ScholarshipsPage() {
  const [{ access, currency }, schemes, initial] = await Promise.all([
    openModule(),
    loadSchemes(),
    loadAwards(),
  ]);

  return (
    <CurrencyProvider currency={currency}>
      <AwardsView initial={initial} schemes={schemes} canEdit={access.canEdit} />
    </CurrencyProvider>
  );
}

export const Route = createFileRoute("/_workspace/scholarships/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(ScholarshipsPage, { params }),
  component: PageOutput,
});
