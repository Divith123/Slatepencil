import { useCallback, useEffect, useState } from "react";

/** What a table needs to show and change which of its rows are ticked. */
export interface RowSelection {
  selected: ReadonlySet<string>;
  /** The ticked rows among those on screen. */
  chosen: string[];
  allSelected: boolean;
  someSelected: boolean;
  onToggle: (id: string) => void;
  /** Ticks every row given, leaving the rest as they are: a shift-click over a run of rows. */
  onSelectMany: (ids: readonly string[]) => void;
  onToggleAll: () => void;
}

/** The ticked rows of a list: toggling one, all of the visible ones, none. */
export function useSelection() {
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());

  const toggle = useCallback((id: string) => {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }, []);

  /** Ticks every id given, or clears them when they are all ticked already. */
  const toggleAll = useCallback((ids: readonly string[]) => {
    setSelected((current) =>
      ids.length > 0 && ids.every((id) => current.has(id)) ? new Set() : new Set(ids),
    );
  }, []);

  const select = useCallback((ids: readonly string[]) => {
    setSelected((current) => new Set([...current, ...ids]));
  }, []);

  const clear = useCallback(() => setSelected(new Set()), []);

  const remove = useCallback((ids: readonly string[]) => {
    setSelected((current) => new Set([...current].filter((id) => !ids.includes(id))));
  }, []);

  /** The selection as a table sees it, given the ids of the rows on screen. */
  const of = (ids: readonly string[]): RowSelection => {
    const chosen = ids.filter((id) => selected.has(id));
    return {
      selected,
      chosen,
      allSelected: ids.length > 0 && chosen.length === ids.length,
      someSelected: chosen.length > 0,
      onToggle: toggle,
      onSelectMany: select,
      onToggleAll: () => toggleAll(ids),
    };
  };

  return { selected, toggle, select, toggleAll, clear, remove, of };
}

/**
 * Calls `onClose` when Escape is pressed while `active`, unless a menu, list or dialog is open,
 * which Escape should close first. A popup that has closed can stay mounted, so only open ones
 * count.
 */
export function useEscapeToClose(active: boolean, onClose: () => void): void {
  useEffect(() => {
    if (!active) return;
    const handle = (event: KeyboardEvent) => {
      if (
        event.key === "Escape" &&
        !document.querySelector(
          "[role=dialog][data-open], [role=menu][data-open], [role=listbox][data-open]",
        )
      ) {
        onClose();
      }
    };
    document.addEventListener("keydown", handle);
    return () => document.removeEventListener("keydown", handle);
  }, [active, onClose]);
}

/** The records of a small list that is kept whole on the page: replacing one, dropping one, adding some. */
export function useRecords<T extends { id: string }>(initial: T[]) {
  const [items, setItems] = useState(initial);
  const [seen, setSeen] = useState(initial);
  // A fresh list from the server (after an import, say) replaces what was kept; edits in between
  // show from the replies.
  if (initial !== seen) {
    setSeen(initial);
    setItems(initial);
  }
  return {
    items,
    setItems,
    replace: (next: T) =>
      setItems((current) => current.map((item) => (item.id === next.id ? next : item))),
    drop: (id: string) => setItems((current) => current.filter((item) => item.id !== id)),
    add: (added: T[]) => setItems((current) => [...current, ...added]),
  };
}

/**
 * The record panel of a list page: what it shows (`null` when it is shut), a way to change that,
 * the last thing it showed, which stays on screen while the panel slides shut, and a close that
 * Escape also calls.
 */
export function useRecordPanel<Panel>(initial: Panel | null = null) {
  const [panel, setPanel] = useState<Panel | null>(initial);
  const shown = useLastValue(panel);
  const closePanel = useCallback(() => setPanel(null), []);
  useEscapeToClose(panel !== null, closePanel);
  return { panel, setPanel, shown, closePanel };
}

/**
 * How many times a panel has been opened: it goes up each time `open` turns on. Use it as the
 * `key` of the panel's content, so a panel that was closed (and kept on screen while it slid shut)
 * starts afresh when it opens again, instead of showing what was typed and where it got stuck.
 */
export function usePanelOpening(open: boolean): number {
  const [state, setState] = useState({ open, count: open ? 1 : 0 });
  if (state.open !== open) setState({ open, count: open ? state.count + 1 : state.count });
  return state.count;
}

/**
 * The latest value that was not null. A panel that closes sets its state to null, but its content
 * must stay on screen while the panel slides shut; this keeps it.
 */
export function useLastValue<T>(value: T | null): T | null {
  const [last, setLast] = useState<T | null>(value);
  if (value !== null && value !== last) setLast(value);
  return value ?? last;
}
