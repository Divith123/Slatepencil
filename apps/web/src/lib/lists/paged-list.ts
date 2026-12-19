import { useCallback, useEffect, useMemo, useRef, useState } from "react";

/**
 * One page of a list, and how many records the whole list holds. `meta` carries anything else that
 * describes the whole list and changes with the filters, such as a total of money.
 */
export interface Page<Item, Meta = undefined> {
  items: Item[];
  total: number;
  meta?: Meta;
}

type Filters = Record<string, string>;
type Query<F extends Filters> = F & { q: string };

const sameQuery = <F extends Filters>(a: Query<F>, b: Query<F>) =>
  Object.keys(a).every((key) => a[key] === b[key]);

/** The text, as it was a moment ago: it follows the input once typing pauses. */
function useDebounced(value: string, delayMs: number): string {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setDebounced(value), delayMs);
    return () => clearTimeout(timer);
  }, [value, delayMs]);
  return debounced;
}

/**
 * The records of a list page: the first page the server rendered, then whatever the search and
 * filters ask for, with more pages as the person scrolls. A reply that arrives after the question
 * has changed is dropped. `fetchPage` must not change between renders, so define it at module level.
 */
export function usePagedList<Item extends { id: string }, F extends Filters, Meta = undefined>({
  initial,
  defaultFilters,
  fetchPage,
  failure,
  loadOnMount = false,
}: {
  initial: Page<Item, Meta>;
  defaultFilters: F;
  fetchPage: (query: Query<F>, offset: number, signal: AbortSignal) => Promise<Page<Item, Meta>>;
  /** What to say when a page cannot be loaded and the error has no message of its own. */
  failure: string;
  /** Ask for the first page as soon as the list appears, for a list the server did not render. */
  loadOnMount?: boolean;
}) {
  const [searchText, setSearchText] = useState("");
  const [filters, setFilters] = useState<F>(defaultFilters);
  const q = useDebounced(searchText, 250);
  const query = useMemo(() => ({ ...filters, q }) as Query<F>, [q, filters]);

  const [items, setItems] = useState(initial.items);
  const [total, setTotal] = useState(initial.total);
  const [meta, setMeta] = useState(initial.meta);
  const [loading, setLoading] = useState(loadOnMount);
  const [error, setError] = useState<string | null>(null);
  const latest = useRef(0);
  const shown = useRef<Query<F> | null>(
    loadOnMount ? null : ({ ...defaultFilters, q: "" } as Query<F>),
  );
  const controller = useRef<AbortController | null>(null);
  const removed = useRef(new Set<string>());

  const load = useCallback(
    async (next: Query<F>, offset: number) => {
      controller.current?.abort();
      const abort = new AbortController();
      controller.current = abort;
      const ticket = ++latest.current;
      setLoading(true);
      setError(null);
      try {
        const page = await fetchPage(next, offset, abort.signal);
        if (ticket !== latest.current) return;
        shown.current = next;
        // A page asked for before a record was removed can arrive after; it must not bring it back.
        const kept = page.items.filter((item) => !removed.current.has(item.id));
        setItems((current) => (offset === 0 ? kept : [...current, ...kept]));
        setTotal(page.total - (page.items.length - kept.length));
        setMeta(page.meta);
      } catch (cause) {
        if (abort.signal.aborted) return;
        setError(cause instanceof Error ? cause.message : failure);
      } finally {
        if (ticket === latest.current) setLoading(false);
      }
    },
    [fetchPage, failure],
  );

  useEffect(() => {
    // The server already sent the default list; asking again would only flash it.
    if (shown.current !== null && sameQuery(query, shown.current)) return;
    void load(query, 0);
  }, [query, load]);

  const loadMore = useCallback(() => {
    if (loading || items.length >= total) return;
    void load(shown.current ?? query, items.length);
  }, [load, loading, items.length, total, query]);

  const reload = useCallback(() => load(query, 0), [load, query]);

  /** Changes one filter, leaving the others as they are. */
  const setFilter = useCallback(
    <K extends keyof F>(key: K, value: F[K]) =>
      setFilters((current) => ({ ...current, [key]: value })),
    [],
  );

  /** What a control for one filter needs: its value now, and a way to change just it. */
  const bind = <K extends keyof F>(key: K) => ({
    value: filters[key],
    onChange: (next: F[K]) => setFilter(key, next),
  });

  const patch = useCallback((next: Item) => {
    setItems((current) => current.map((item) => (item.id === next.id ? next : item)));
  }, []);

  const remove = useCallback((ids: readonly string[]) => {
    for (const id of ids) removed.current.add(id);
    setItems((current) => current.filter((item) => !ids.includes(item.id)));
    setTotal((current) => Math.max(0, current - ids.length));
  }, []);

  return {
    query,
    searchText,
    setSearchText,
    filters,
    setFilters,
    setFilter,
    bind,
    items,
    total,
    meta,
    loading,
    error,
    loadMore,
    reload,
    patch,
    remove,
  };
}

/**
 * The address query for one page of a list: the `limit` and `offset`, then every value of `params`
 * that is not blank. Text is trimmed first, so a search of spaces asks for everything.
 */
export function pageQuery(params: Record<string, string>, limit: number, offset: number): string {
  const query = new URLSearchParams({ limit: String(limit), offset: String(offset) });
  for (const [key, value] of Object.entries(params)) {
    if (value.trim() !== "") query.set(key, value.trim());
  }
  return query.toString();
}
