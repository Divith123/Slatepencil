import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { SchemesView } from "../_components/schemes/schemes-view";
import { CurrencyProvider } from "@/lib/format/currency-context";
import { loadSchemes, openModule } from "../_lib/load";

/** The scholarships on offer. */
async function SchemesPage() {
  const [{ access, currency }, schemes] = await Promise.all([openModule(), loadSchemes()]);

  return (
    <CurrencyProvider currency={currency}>
      <SchemesView schemes={schemes} canEdit={access.canEdit} />
    </CurrencyProvider>
  );
}

export const Route = createFileRoute("/_workspace/scholarships/schemes/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(SchemesPage, { params }),
  component: PageOutput,
});
