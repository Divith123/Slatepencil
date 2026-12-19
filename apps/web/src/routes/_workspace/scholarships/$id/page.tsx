import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { AwardPage } from "../_components/awards/award-page";
import { CurrencyProvider } from "@/lib/format/currency-context";
import { loadAward, openModule } from "../_lib/load";

/** One application on a page of its own: the fee lines it took money off, and what happened to it. */
async function AwardRoute({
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
  const award = await loadAward(id);
  if (!award) notFound();

  return (
    <CurrencyProvider currency={currency}>
      <AwardPage
        initial={award}
        initialTab={tab}
        canEdit={access.canEdit}
        canDecide={access.canDecide}
      />
    </CurrencyProvider>
  );
}

export const Route = createFileRoute("/_workspace/scholarships/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(AwardRoute, { params, search: deps }),
  component: PageOutput,
});
