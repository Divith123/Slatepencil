import { useCallback, useState, useSyncExternalStore } from "react";
import { usePathname } from "@/lib/nav";

import { NAVIGATION_DRAWER_SIZES, useIsMobile } from "@repo/ui";

import { readStored, storedSize, subscribeToStore, writeStored } from "../browser/local-store";

const EXPANDED_KEY = "slatepencil.navigation.expanded";
const WIDTH_KEY = "slatepencil.navigation.width";

const readExpanded = () => readStored(EXPANDED_KEY);
const readWidth = () => readStored(WIDTH_KEY);
const readNothing = () => null;

/**
 * Open state and width of the side navigation, remembered per browser. On a
 * phone the drawer is an overlay: it always starts closed and closes again
 * after every navigation.
 */
export function useNavigationState() {
  const isMobile = useIsMobile();
  const pathname = usePathname();
  const storedExpanded = useSyncExternalStore(subscribeToStore, readExpanded, readNothing);
  const storedWidth = useSyncExternalStore(subscribeToStore, readWidth, readNothing);

  const [overlayOpen, setOverlayOpen] = useState(false);
  const [overlayPath, setOverlayPath] = useState(pathname);
  if (pathname !== overlayPath) {
    setOverlayPath(pathname);
    setOverlayOpen(false);
  }

  const width = storedSize(storedWidth, NAVIGATION_DRAWER_SIZES);
  const expanded = isMobile ? overlayOpen : storedExpanded !== "false";

  const setExpanded = useCallback(
    (next: boolean) => {
      if (isMobile) setOverlayOpen(next);
      else writeStored(EXPANDED_KEY, String(next));
    },
    [isMobile],
  );
  const setWidth = useCallback(
    (next: number) => writeStored(WIDTH_KEY, String(Math.round(next))),
    [],
  );

  return { expanded, setExpanded, width, setWidth };
}
