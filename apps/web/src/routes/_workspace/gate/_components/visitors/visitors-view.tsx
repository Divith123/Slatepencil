import { SegmentedControl } from "@repo/ui";

import type { VisitDto } from "@/lib/domain/gate";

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
import { fetchVisits } from "../../_lib/gate-api";
import { SignInPanel } from "./sign-in-panel";
import { VisitPanel } from "./visit-panel";
import { VisitorsTable } from "./visitors-table";

type Panel = { kind: "sign-in" } | { kind: "visit"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", show: "inside" };

async function fetchVisitPage(
  { q, show }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<VisitDto>> {
  const page = await fetchVisits(
    { q, show: show === "all" ? "all" : "inside" },
    offset,
    PAGE,
    signal,
  );
  return { items: page.visits, total: page.total };
}

/** The visitors: who is inside now, or everyone who came, with a way to sign someone in or out. */
export function VisitorsView({
  initial,
  canWrite,
}: {
  initial: { visits: VisitDto[]; total: number };
  canWrite: boolean;
}) {
  const { list, panel, setPanel, shown, closePanel, items, total, empty, filtered } =
    useManagedList<VisitDto, Panel, typeof DEFAULT_FILTERS>({
      initial: { items: initial.visits, total: initial.total },
      defaultFilters: DEFAULT_FILTERS,
      fetchPage: fetchVisitPage,
      failure: "The visitors could not be loaded.",
    });

  const open = shown?.kind === "visit" ? items.find((one) => one.id === shown.id) : undefined;
  const all = list.query.show === "all";

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton
            label="Sign a visitor in"
            onClick={() => setPanel({ kind: "sign-in" })}
          />
        ) : undefined
      }
      empty={
        empty && !all ? (
          <EmptyList
            title="Nobody is inside"
            description="Visitors show here from the moment they are signed in until they are signed out."
            actions={[
              canWrite && {
                label: "Sign a visitor in",
                onClick: () => setPanel({ kind: "sign-in" }),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Visitors view",
        start: (
          <ViewName
            name={all ? "Everyone who came" : "Inside now"}
            count={total.toLocaleString("en-US")}
          />
        ),
        details: (
          <SegmentedControl
            aria-label="Which visitors"
            value={all ? "all" : "inside"}
            onValueChange={(next) => list.setFilter("show", next === "all" ? "all" : "inside")}
            options={[
              { value: "inside", label: "Inside now" },
              { value: "all", label: "Everyone" },
            ]}
          />
        ),
        end: (
          <RecordSearch
            label="Search visitors"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "sign-in" ? "Sign a visitor in" : "Visitor",
        content:
          shown?.kind === "sign-in" ? (
            <SignInPanel
              key="sign-in"
              onDone={() => {
                void list.reload();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "visit" && open ? (
            <VisitPanel
              key={`${open.id}-${open.leftAt ?? "in"}`}
              visit={open}
              canEdit={canWrite}
              onChanged={() => {
                void list.reload();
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
          noMatch={filtered || all ? "No visitors match this search." : "Nobody is inside."}
        />
      ) : (
        <VisitorsTable
          visits={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "visit" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "visit", id })}
        />
      )}
    </RecordListLayout>
  );
}
