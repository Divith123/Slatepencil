import { useEffect, useSyncExternalStore } from "react";
import { usePathname } from "@/lib/nav";

import { createListeners } from "../browser/listeners";

/*
 * A click on the side navigation should be answered at once, not when the server has the next
 * page. The address asked for is remembered here from the click until the address changes, so the item can
 * light up straight away; the page itself shows its skeleton until it is ready.
 */

/** A navigation that never arrives (a refused or abandoned one) must not leave its item lit. */
const GIVE_UP_MS = 6000;

const listeners = createListeners();
let pendingPath: string | null = null;
let giveUp: ReturnType<typeof setTimeout> | undefined;

const pathOf = (href: string): string => href.split(/[?#]/, 1)[0] ?? href;

/** The address a click asked for and that has not arrived yet, or null. */
export const getNavigationTarget = (): string | null => pendingPath;

/**
 * Notes that a click asked for `href` while the page shows `current`. Only other pages inside the
 * app count: the page already on screen never "arrives", so it must not be waited for.
 */
export function beginNavigation(href: string, current: string): void {
  const path = pathOf(href);
  if (!href.startsWith("/") || path === current || path === pendingPath) return;
  pendingPath = path;
  clearTimeout(giveUp);
  giveUp = setTimeout(endNavigation, GIVE_UP_MS);
  listeners.emit();
}

/** Notes that the address changed, so nothing is on its way any more. */
export function endNavigation(): void {
  clearTimeout(giveUp);
  if (pendingPath === null) return;
  pendingPath = null;
  listeners.emit();
}

function useNavigationTarget(): string | null {
  return useSyncExternalStore(listeners.subscribe, getNavigationTarget, () => null);
}

/** Clears the pending click whenever the address changes, so the shell does not have to remember to. */
export function useEndNavigationOnArrival(): void {
  const pathname = usePathname();
  useEffect(() => {
    endNavigation();
  }, [pathname]);
}

/** The path to light up in the navigation: the one just clicked, or the one on screen. */
export function useShownPath(): string {
  const pathname = usePathname();
  return useNavigationTarget() ?? pathname;
}

/** What `clickedHref` needs of a click; a real mouse event satisfies it, and so does a plain object in a test. */
export interface LinkClick {
  target: EventTarget | { closest?: (selector: string) => LinkElement | null } | null;
  defaultPrevented: boolean;
  button: number;
  metaKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
}

interface LinkElement {
  getAttribute: (name: string) => string | null;
}

/**
 * The address of the link a click landed on, when it is a plain in-app link. A primary click with no
 * modifier key is the one that makes a page change, so a click with Ctrl, Cmd, Shift or Alt (a new tab
 * or window), a middle click and a link that opens elsewhere are left out. `defaultPrevented` is not
 * looked at: the router's `Link` prevents the browser's own navigation exactly because it is taking the
 * click over, so a prevented click on a link is the normal case here.
 */
export function clickedHref(event: LinkClick): string | null {
  if (event.button !== 0) return null;
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return null;
  const target = event.target as { closest?: (selector: string) => LinkElement | null } | null;
  const element = target?.closest?.("a[href]") ?? null;
  if (!element || element.getAttribute("target") === "_blank") return null;
  const href = element.getAttribute("href");
  return href !== null && href.startsWith("/") ? href : null;
}
