import { useCallback, useMemo, useState, useSyncExternalStore } from "react";

import {
  EMPTY_VIEW,
  canMove,
  clampWidth,
  hiddenColumns,
  hideColumn,
  isDefaultView,
  moveColumn,
  parseView,
  resetWidth,
  setWidth,
  showColumn,
  trackTemplate,
  visibleColumns,
  widthOf,
  type ColumnSpec,
  type GridView,
} from "./grid-view";
import { readStored, subscribeToStore, writeStored } from "@/lib/browser/local-store";

const known = new Map<string, { raw: string | null; view: GridView }>();

const storageName = (key: string) => `slatepencil.grid.${key}`;

/** The saved arrangement. The same object comes back until the stored text changes. */
function readView(key: string): GridView {
  const raw = readStored(storageName(key));
  const hit = known.get(key);
  if (hit && hit.raw === raw) return hit.view;
  const view = parseView(raw);
  known.set(key, { raw, view });
  return view;
}

function writeView(key: string, view: GridView) {
  const raw = isDefaultView(view) ? null : JSON.stringify(view);
  known.set(key, { raw, view });
  writeStored(storageName(key), raw);
}

/**
 * How a table is arranged, kept in the browser so it is the same next time: which columns show,
 * in what order, how wide. A column being dragged is held here until the pointer lets go.
 */
export function useGridView<C extends ColumnSpec>(key: string, columns: readonly C[]) {
  const stored = useSyncExternalStore(
    subscribeToStore,
    () => readView(key),
    () => EMPTY_VIEW,
  );
  const [dragging, setDragging] = useState<Record<string, number>>({});

  const view = useMemo(
    () =>
      Object.keys(dragging).length === 0
        ? stored
        : { ...stored, widths: { ...stored.widths, ...dragging } },
    [stored, dragging],
  );

  const update = useCallback(
    (change: (current: GridView) => GridView) => writeView(key, change(readView(key))),
    [key],
  );

  const shown = useMemo(() => visibleColumns(columns, view), [columns, view]);
  const hidden = useMemo(() => hiddenColumns(columns, view), [columns, view]);

  return {
    shown,
    hidden,
    isDefault: isDefaultView(stored),
    widthOf: (column: ColumnSpec) => widthOf(column, view),
    template: (selectable: boolean) => trackTemplate(shown, view, selectable),
    canMove: (id: string, by: -1 | 1) => canMove(columns, view, id, by),
    move: (id: string, by: -1 | 1) => update((current) => moveColumn(columns, current, id, by)),
    hide: (id: string) => update((current) => hideColumn(current, id)),
    show: (id: string) => update((current) => showColumn(columns, current, id)),
    reset: () => {
      setDragging({});
      writeView(key, EMPTY_VIEW);
    },
    /** The column is being dragged: follow the pointer without saving every step. */
    dragTo: (id: string, width: number) =>
      setDragging((current) => ({ ...current, [id]: clampWidth(width) })),
    /** The pointer was let go: keep the width. */
    settle: () => {
      const final = dragging;
      setDragging({});
      if (Object.keys(final).length === 0) return;
      update((current) =>
        Object.entries(final).reduce((next, [id, width]) => setWidth(next, id, width), current),
      );
    },
    /** Double-clicking a column's edge: give it its own width back. */
    restoreWidth: (id: string) => {
      setDragging((current) => {
        const { [id]: _dropped, ...rest } = current;
        return rest;
      });
      update((current) => resetWidth(current, id));
    },
  };
}
