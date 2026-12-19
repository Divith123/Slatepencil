import { useCallback, useMemo, useState } from "react";

import type { BuildingDto, StayDto } from "@/lib/domain/hostel";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchBuildings, fetchStays } from "../../_lib/hostel-api";
import { freeBeds } from "../../_lib/places";
import { CheckInPanel } from "./check-in-panel";
import { ResidentsTable } from "./residents-table";
import { StayPanel } from "./stay-panel";

type Panel = { kind: "check-in" } | { kind: "stay"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", buildingId: "" };

async function fetchStayPage(
  { q, buildingId }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<StayDto>> {
  const page = await fetchStays({ q, buildingId }, offset, PAGE, signal);
  return { items: page.stays, total: page.total };
}

/** Who sleeps where now: one row per resident, a way to give a bed, and to move or check someone out. */
export function ResidentsView({
  initial,
  initialBuildings,
  canWrite,
}: {
  initial: { stays: StayDto[]; total: number };
  initialBuildings: BuildingDto[];
  canWrite: boolean;
}) {
  const terms = useTerms();
  const [buildings, setBuildings] = useState(initialBuildings);
  const { list, panel, setPanel, shown, closePanel, items, total, empty, filtered } =
    useManagedList<StayDto, Panel, typeof DEFAULT_FILTERS>({
      initial: { items: initial.stays, total: initial.total },
      defaultFilters: DEFAULT_FILTERS,
      fetchPage: fetchStayPage,
      failure: "The residents could not be loaded.",
    });

  const beds = useMemo(() => freeBeds(buildings), [buildings]);
  const open = shown?.kind === "stay" ? items.find((one) => one.id === shown.id) : undefined;

  /** Something changed who sleeps where: read the list and the free beds again. */
  const changed = useCallback(() => {
    void list.reload();
    fetchBuildings()
      .then(setBuildings)
      .catch(() => undefined);
  }, [list]);

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="Give a bed" onClick={() => setPanel({ kind: "check-in" })} />
        ) : undefined
      }
      empty={
        empty && buildings.length > 0 ? (
          <EmptyList
            title="Nobody has a bed yet"
            description={`Give a bed to ${lower(terms.person.one)} and they show up here, and on tonight's roll.`}
            actions={[
              canWrite && { label: "Give a bed", onClick: () => setPanel({ kind: "check-in" }) },
            ]}
          />
        ) : empty ? (
          <EmptyList
            title="Add a building first"
            description="Beds live in rooms, and rooms in buildings. Set those up, then give out beds."
            actions={[{ label: "Go to Rooms & beds", href: "/hostel" }]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Residents view",
        start: <ViewName name="Residents" count={total.toLocaleString("en-US")} />,
        details: (
          <OptionSelect
            size="sm"
            label="Building"
            value={list.query.buildingId === "" ? null : list.query.buildingId}
            noneLabel="All buildings"
            options={buildings.map((one) => ({ value: one.id, label: one.name }))}
            onChange={(next) => list.setFilter("buildingId", next ?? "")}
          />
        ),
        end: (
          <RecordSearch
            label={`Search ${lower(terms.person.many)}`}
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "check-in" ? "Give a bed" : "Resident",
        content:
          shown?.kind === "check-in" ? (
            <CheckInPanel
              key="check-in"
              beds={beds}
              onDone={() => {
                changed();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "stay" && open ? (
            <StayPanel
              key={open.id}
              stay={open}
              beds={freeBeds(buildings, open.bedId)}
              canEdit={canWrite}
              onChanged={() => {
                changed();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={filtered ? "No residents match this search." : "Nobody has a bed yet."}
        />
      ) : (
        <ResidentsTable
          stays={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "stay" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "stay", id })}
        />
      )}
    </RecordListLayout>
  );
}
