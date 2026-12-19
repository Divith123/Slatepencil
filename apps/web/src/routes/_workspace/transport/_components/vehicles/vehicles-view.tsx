import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import type { Page } from "@/lib/lists/paged-list";
import { deleteVehicle, fetchVehicles } from "../../_lib/transport-api";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import type { Vehicle } from "../../_lib/types";
import { NewVehiclePanel } from "./new-vehicle-panel";
import { VehiclePanel } from "./vehicle-panel";
import { VehiclesTable } from "./vehicles-table";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

type Panel = { kind: "vehicle"; id?: string } | null;

const DEFAULT_FILTERS = { q: "" };

/** The server keeps the whole fleet in one go, so the search is answered here. */
async function fetchVehiclePage(
  { q }: typeof DEFAULT_FILTERS,
  _offset: number,
  signal: AbortSignal,
): Promise<Page<Vehicle>> {
  const vehicles = await fetchVehicles(signal);
  const text = q.trim().toLowerCase();
  const matched =
    text === ""
      ? vehicles
      : vehicles.filter(
          (one) =>
            one.name.toLowerCase().includes(text) ||
            one.registrationNumber.toLowerCase().includes(text) ||
            one.driverName.toLowerCase().includes(text),
        );
  return { items: matched, total: matched.length };
}

/** The fleet: one row per vehicle, with its driver and how many seats it has. */
export function VehiclesView({
  initial,
  canWrite,
  canDelete,
}: {
  initial: Vehicle[];
  canWrite: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const { list, panel, setPanel, shown, closePanel, removal, items, total, empty } = useManagedList<
    Vehicle,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial, total: initial.length },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchVehiclePage,
    failure: "The vehicles could not be loaded.",
    remove: (vehicle) => deleteVehicle(vehicle.id),
  });

  const open =
    shown?.kind === "vehicle" && shown.id ? items.find((one) => one.id === shown.id) : undefined;

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="New vehicle" onClick={() => setPanel({ kind: "vehicle" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="rocket"
            title="No vehicles yet"
            description={`The buses, vans and cars the ${lower(terms.institution.one)} runs appear here.`}
            actions={[
              canWrite && { label: "Add a vehicle", onClick: () => setPanel({ kind: "vehicle" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Vehicles view",
        start: <ViewName name="Fleet" count={total.toLocaleString("en-US")} />,
        end: (
          <RecordSearch
            label="Search vehicles"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: "Vehicle",
        content: open ? (
          <VehiclePanel
            key={open.id}
            vehicle={open}
            canEdit={canWrite}
            canDelete={canDelete}
            onChanged={() => void list.reload()}
            onDelete={() => removal.ask(open)}
            onClose={closePanel}
          />
        ) : shown?.kind === "vehicle" ? (
          <NewVehiclePanel
            key="new"
            attendantRequired={items.some((one) => one.attendantRequired)}
            onChanged={() => void list.reload()}
            onClose={closePanel}
          />
        ) : null,
      }}
      confirm={removal.dialog(
        "Remove this vehicle?",
        (item) => `${item.name} will be removed for good.`,
        "Remove vehicle",
      )}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No vehicles match this search." />
      ) : (
        <VehiclesTable
          vehicles={items}
          openId={panel?.kind === "vehicle" ? (panel.id ?? null) : null}
          onOpen={(id) => setPanel({ kind: "vehicle", id })}
        />
      )}
    </RecordListLayout>
  );
}
