import { useCallback, useSyncExternalStore } from "react";

import { readStored, subscribeToStore, writeStored } from "@/lib/browser/local-store";

/** An area with more planned modules than this starts with them folded away. */
const DENSE_PLANNED = 5;

const readNothing = () => null;

/**
 * Whether an area shows its planned modules, and a way to flip it. Until the person chooses, a dense
 * area keeps them folded and a small one shows them; the choice is remembered in this browser.
 */
export function usePlannedOpen(areaId: string, plannedCount: number): [boolean, () => void] {
  const key = `slatepencil.nav.planned.${areaId}`;
  const stored = useSyncExternalStore(subscribeToStore, () => readStored(key), readNothing);
  const open = stored === null ? plannedCount <= DENSE_PLANNED : stored === "open";
  const toggle = useCallback(() => writeStored(key, open ? "closed" : "open"), [key, open]);
  return [open, toggle];
}
