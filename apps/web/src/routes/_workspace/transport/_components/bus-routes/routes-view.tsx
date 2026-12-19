import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import type { Page } from "@/lib/lists/paged-list";
import { deleteRoute, fetchRoutes } from "../../_lib/transport-api";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import type { Route } from "../../_lib/types";
import { NewRoutePanel } from "./new-route-panel";
import { RoutePanel } from "./route-panel";
import { RoutesTable } from "./routes-table";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

type Panel = { kind: "route"; id?: string } | { kind: "import" } | null;

const DEFAULT_FILTERS = { q: "" };

/** The server keeps every route in one go, so the search is answered here. */
async function fetchRoutePage(
  { q }: typeof DEFAULT_FILTERS,
  _offset: number,
  signal: AbortSignal,
): Promise<Page<Route>> {
  const routes = await fetchRoutes(signal);
  const text = q.trim().toLowerCase();
  const matched =
    text === ""
      ? routes
      : routes.filter(
          (one) =>
            one.name.toLowerCase().includes(text) ||
            one.code.toLowerCase().includes(text) ||
            (one.vehicleName ?? "").toLowerCase().includes(text),
        );
  return { items: matched, total: matched.length };
}

/** The roads the bus runs: one row per route, with who sits on each. */
export function RoutesView({
  initial,
  vehicles,
  currency,
  canWrite,
  canDelete,
}: {
  initial: Route[];
  vehicles: { id: string; name: string }[];
  currency: string;
  canWrite: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const { list, panel, setPanel, shown, closePanel, removal, items, total, empty } = useManagedList<
    Route,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial, total: initial.length },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchRoutePage,
    failure: "The routes could not be loaded.",
    remove: (route) => deleteRoute(route.id),
  });

  const open =
    shown?.kind === "route" && shown.id ? items.find((one) => one.id === shown.id) : undefined;

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="New route" onClick={() => setPanel({ kind: "route" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="drone"
            title="No routes yet"
            description={`Lay the roads the bus runs, then give ${lower(terms.person.many)} a seat on each.`}
            actions={[
              canWrite && {
                label: "Import from a spreadsheet",
                onClick: () => setPanel({ kind: "import" }),
              },
              canWrite && { label: "Add a route", onClick: () => setPanel({ kind: "route" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Routes view",
        start: <ViewName name="All routes" count={total.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch
              label="Search routes"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            {canWrite ? (
              <BulkImportMenu kind="transport" onImport={() => setPanel({ kind: "import" })} />
            ) : undefined}
          </>
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "import" ? "Import seats" : "Route",
        content:
          shown?.kind === "route" && open ? (
            <RoutePanel
              key={open.id}
              route={open}
              vehicles={vehicles}
              currency={currency}
              canEdit={canWrite}
              canDelete={canDelete}
              onChanged={() => void list.reload()}
              onDelete={() => removal.ask(open)}
              onClose={closePanel}
            />
          ) : shown?.kind === "route" ? (
            <NewRoutePanel
              key="new"
              vehicles={vehicles}
              currency={currency}
              onChanged={() => void list.reload()}
              onClose={closePanel}
            />
          ) : shown?.kind === "import" ? (
            <BulkImportPanel
              kind="transport"
              onImported={() => void list.reload()}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        "Take this route off the road?",
        (item) => `${item.name} and every seat on it will be removed for good.`,
        "Remove route",
      )}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No routes match this search." />
      ) : (
        <RoutesTable
          routes={items}
          currency={currency}
          openId={panel?.kind === "route" ? (panel.id ?? null) : null}
          onOpen={(id) => setPanel({ kind: "route", id })}
        />
      )}
    </RecordListLayout>
  );
}
