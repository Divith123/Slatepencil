import { usePagedList, type Page } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useRemoval } from "@/routes/_components/records/use-removal";

/** For a list whose rows are never deleted: asking to remove one does nothing. */
const keepRow = (): Promise<void> => Promise.resolve();

/**
 * The list of one screen of a module: rows from the server, the open panel, and the removal that
 * forgets a deleted row. The routes and vehicles of Transport and the buildings of the Hostel are
 * the same shape, so they share this.
 */
export function useManagedList<
  Item extends { id: string },
  Panel,
  Filters extends Record<string, string>,
>({
  initial,
  defaultFilters,
  fetchPage,
  failure,
  remove = keepRow,
  panelInitial = null,
}: {
  initial: Page<Item>;
  defaultFilters: Filters;
  fetchPage: (query: Filters, offset: number, signal: AbortSignal) => Promise<Page<Item>>;
  failure: string;
  /** How a row is deleted; leave out for a list whose rows are never deleted. */
  remove?: (item: Item) => Promise<void>;
  panelInitial?: Panel | null;
}) {
  const list = usePagedList({ initial, defaultFilters, fetchPage, failure });
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(panelInitial);

  /** The id a panel holds, when it holds one; panels come in unions, so the check is guarded. */
  const panelIdOf = (value: Panel | null | undefined): string | undefined =>
    typeof value === "object" && value !== null && "id" in value
      ? (value as { id?: string }).id
      : undefined;

  const removal = useRemoval<Item>({
    remove,
    onRemoved: (item) => {
      list.remove([item.id]);
      if (panelIdOf(panel) === item.id) setPanel(null);
    },
  });

  const { items, total, query } = list;
  const filtered = Object.values(query).some((value) => value !== "");
  return {
    list,
    panel,
    setPanel,
    shown,
    closePanel,
    removal,
    items,
    total,
    query,
    filtered,
    // Nothing here at all, as opposed to nothing matching a search.
    empty: total === 0 && !filtered && !list.loading,
  };
}
