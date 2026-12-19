import { useCallback, useSyncExternalStore } from "react";

import { SIDE_PANEL_SIZES } from "@repo/ui";

import { readStored, storedSize, subscribeToStore, writeStored } from "../browser/local-store";
import { createPortalSlot } from "./portal-slot";

const slot = createPortalSlot();

/** A callback ref for the element beside the page body that holds the side panel. */
export const registerPanelSlot = slot.register;

/** Renders its children in the side-panel position of the shell, beside the page. */
export const SidePanelPortal = slot.Slot;

const WIDTH_KEY = "slatepencil.sidepanel.width";
const readWidth = () => readStored(WIDTH_KEY);
const readNothing = () => null;

/** The side panel's width, remembered per browser and kept within the panel's limits. */
export function useSidePanelWidth() {
  const stored = useSyncExternalStore(subscribeToStore, readWidth, readNothing);
  const width = storedSize(stored, SIDE_PANEL_SIZES);
  const setWidth = useCallback(
    (next: number) => writeStored(WIDTH_KEY, String(Math.round(next))),
    [],
  );
  return { width, setWidth };
}
