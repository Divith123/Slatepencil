import type { BuildingDto } from "@/lib/domain/hostel";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { deleteBuilding, fetchBuildings } from "../../_lib/hostel-api";
import { BuildingPanel } from "./building-panel";
import { BuildingsTable } from "./buildings-table";
import { NewBuildingPanel } from "./new-building-panel";

type Panel = { kind: "building"; id?: string } | null;

const DEFAULT_FILTERS = { q: "" };

/** The server keeps every building in one go, so the search is answered here. */
async function fetchBuildingPage(
  { q }: typeof DEFAULT_FILTERS,
  _offset: number,
  signal: AbortSignal,
): Promise<Page<BuildingDto>> {
  const buildings = await fetchBuildings(signal);
  const text = q.trim().toLowerCase();
  const matched =
    text === ""
      ? buildings
      : buildings.filter(
          (one) =>
            one.name.toLowerCase().includes(text) ||
            one.code.toLowerCase().includes(text) ||
            one.wardenName.toLowerCase().includes(text),
        );
  return { items: matched, total: matched.length };
}

/** The hostel as built: one row per building, and beside it the rooms and beds of the one that is open. */
export function BuildingsView({
  initial,
  canWrite,
  canDelete,
}: {
  initial: BuildingDto[];
  canWrite: boolean;
  canDelete: boolean;
}) {
  const { list, panel, setPanel, shown, closePanel, removal, items, total, empty } = useManagedList<
    BuildingDto,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial, total: initial.length },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchBuildingPage,
    failure: "The buildings could not be loaded.",
    remove: (building) => deleteBuilding(building.id),
  });

  const open = shown?.id ? items.find((one) => one.id === shown.id) : undefined;
  const beds = items.reduce((sum, one) => sum + one.capacity, 0);
  const used = items.reduce((sum, one) => sum + one.occupied, 0);

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="New building" onClick={() => setPanel({ kind: "building" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            title="No buildings yet"
            description="Add the blocks where residents sleep, then their rooms and beds."
            actions={[
              canWrite && {
                label: "Add a building",
                onClick: () => setPanel({ kind: "building" }),
              },
            ]}
          />
        ) : undefined
      }
      lead={
        total > 0 ? (
          <StatStrip
            stats={[
              { label: "Buildings", value: String(total) },
              { label: "Beds", value: String(beds), hint: "Switched on, in rooms in use" },
              { label: "In use", value: String(used) },
              { label: "Free", value: String(Math.max(0, beds - used)) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Buildings view",
        start: <ViewName name="All buildings" count={total.toLocaleString("en-US")} />,
        end: (
          <RecordSearch
            label="Search buildings"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: "Building",
        content:
          shown?.kind === "building" && open ? (
            <BuildingPanel
              key={open.id}
              building={open}
              canEdit={canWrite}
              canDelete={canDelete}
              onChanged={() => void list.reload()}
              onDelete={() => removal.ask(open)}
              onClose={closePanel}
            />
          ) : shown?.kind === "building" ? (
            <NewBuildingPanel
              key="new"
              onCreated={(id) => {
                void list.reload();
                setPanel({ kind: "building", id });
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        "Remove this building?",
        (item) =>
          `${item.name}, with its rooms and beds, will be removed for good. A building that has housed anyone cannot be removed, only switched off.`,
        "Remove building",
      )}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No buildings match this search." />
      ) : (
        <BuildingsTable
          buildings={items}
          openId={panel?.id ?? null}
          onOpen={(id) => setPanel({ kind: "building", id })}
        />
      )}
    </RecordListLayout>
  );
}
