/**
 * Puts values in the address of the page without leaving it, so a reload or a shared link opens
 * the same view. A value of `null` takes that part of the address away.
 */
export function replaceSearchParams(changes: Record<string, string | null>): void {
  const url = new URL(window.location.href);
  for (const [key, value] of Object.entries(changes)) {
    if (value === null) url.searchParams.delete(key);
    else url.searchParams.set(key, value);
  }
  window.history.replaceState(null, "", url);
}
