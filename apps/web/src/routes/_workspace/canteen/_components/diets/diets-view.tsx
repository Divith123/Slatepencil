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
import { fetchDiets } from "../../_lib/canteen-api";
import { dietRow, type DietRow } from "../../_lib/rows";
import { DietPanel } from "./diet-panel";
import { DietsTable } from "./diets-table";

type Panel = { kind: "new" } | { kind: "diet"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "" };

async function fetchDietPage(
  { q }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<DietRow>> {
  const page = await fetchDiets(q, offset, PAGE, signal);
  return { items: page.diets.map(dietRow), total: page.total };
}

/**
 * The diet records: the students with something on record. Searching finds anyone, so a record can
 * be made for someone who has none; without a search the list is only those who have one.
 */
export function DietsView({
  initial,
  canEdit,
}: {
  initial: { diets: DietRow[]; total: number };
  canEdit: boolean;
}) {
  const { list, panel, setPanel, shown, closePanel, items, total, empty } = useManagedList<
    DietRow,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial.diets, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchDietPage,
    failure: "The diet records could not be loaded.",
  });
  const open = shown?.kind === "diet" ? items.find((one) => one.id === shown.id) : undefined;

  function done() {
    void list.reload();
    closePanel();
  }

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="Add a diet record" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            title="No diet records yet"
            description="Record what someone must not eat or the diet they follow, and the counter will keep those dishes from them."
            actions={[
              canEdit && { label: "Add a diet record", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Diet records view",
        start: <ViewName name="Diet records" count={total.toLocaleString("en-US")} />,
        end: (
          <RecordSearch
            label="Search diet records"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: "Diet record",
        content:
          shown?.kind === "new" && canEdit ? (
            <DietPanel key="new" diet={null} onDone={done} onClose={closePanel} />
          ) : shown?.kind === "diet" && open ? (
            <DietPanel
              key={`${open.id}-${open.updatedAt}`}
              diet={canEdit ? open : null}
              onDone={done}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch="No one with a diet on record matches this search."
        />
      ) : (
        <DietsTable
          diets={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "diet" ? panel.id : null}
          onOpen={canEdit ? (id) => setPanel({ kind: "diet", id }) : () => undefined}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
