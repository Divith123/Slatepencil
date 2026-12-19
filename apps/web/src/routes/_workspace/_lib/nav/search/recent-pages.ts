import type { SearchDestination } from "./search-items";
import { entryMatches } from "../areas";

/** How many pages the search remembers. */
const KEPT = 5;

/** The storage key: one list per person, so a shared browser never shows one person's pages to another. */
export const recentPagesKey = (userId: string): string => `slatepencil.recent.${userId}`;

/** The page ids a stored list holds. Anything that is not a list of text is forgotten. */
export function parseRecentPages(raw: string | null): string[] {
  if (raw === null) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed)
      ? parsed.filter((id): id is string => typeof id === "string").slice(0, KEPT)
      : [];
  } catch {
    return [];
  }
}

/** The list after opening a page: that page first, once, and no more than are kept. */
export function withRecentPage(ids: readonly string[], id: string): string[] {
  return [id, ...ids.filter((known) => known !== id)].slice(0, KEPT);
}

/** The page that holds this address, among the pages this person may open. */
export function pageAt(
  pages: readonly SearchDestination[],
  pathname: string,
): SearchDestination | undefined {
  return pages.find((page) => entryMatches(page, pathname));
}

/**
 * The remembered pages the person may still open, newest first. The list holds ids only, and each is
 * looked up in the pages allowed now, so a page whose access was taken away, or that this
 * institution does not have, drops out when the search opens (spec 4.2, 11.2).
 */
export function recentDestinations(
  pages: readonly SearchDestination[],
  ids: readonly string[],
): SearchDestination[] {
  return ids.flatMap((id) => pages.filter((page) => page.id === id));
}
