import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { DataRecordsView } from "./_components/data-records-view";
import { loadCatalogue, loadHistory, loadImports, loadRestoreChecks } from "./_lib/load";
import { requireWorkspaceSettings } from "../_lib/route";

/**
 * Downloading the institution's records and proving they would come back, the log of who did, and
 * what spreadsheet imports added. Only those who run the institution may open it.
 */
async function DataRecordsPage({ searchParams }: { searchParams: Promise<{ tab?: string }> }) {
  await Promise.all([requireReadyWorkspace(), requireWorkspaceSettings()]);
  const [catalogue, history, imports, checks, { tab }] = await Promise.all([
    loadCatalogue(),
    loadHistory(),
    loadImports(),
    loadRestoreChecks(),
    searchParams,
  ]);

  return (
    <DataRecordsView
      catalogue={catalogue}
      history={history}
      imports={imports}
      checks={checks}
      initialTab={tab}
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/data/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(DataRecordsPage, { params, search: deps }),
  component: PageOutput,
});
