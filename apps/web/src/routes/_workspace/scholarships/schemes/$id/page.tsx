import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { SchemePage } from "../../_components/schemes/scheme-page";
import { CurrencyProvider } from "@/lib/format/currency-context";
import { loadAwards, loadScheme, openModule } from "../../_lib/load";

/** One scholarship on a page of its own: its terms, and the applications made to it. */
async function SchemeRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const [{ access, currency }, { id }, { tab }] = await Promise.all([
    openModule(),
    params,
    searchParams,
  ]);
  const [scheme, awards] = await Promise.all([loadScheme(id), loadAwards(id)]);
  if (!scheme) notFound();

  return (
    <CurrencyProvider currency={currency}>
      <SchemePage
        initial={scheme}
        awards={awards}
        initialTab={tab}
        canEdit={access.canEdit}
        canDecide={access.canDecide}
      />
    </CurrencyProvider>
  );
}

export const Route = createFileRoute("/_workspace/scholarships/schemes/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(SchemeRoute, { params, search: deps }),
  component: PageOutput,
});
