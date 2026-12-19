import { createListeners } from "./listeners";

const { subscribe, emit } = createListeners();
/** What was written, for browsers that refuse storage: the change then lasts for this visit. */
const memory = new Map<string, string | null>();

/** For `useSyncExternalStore`: hears every change made through `writeStored`, and changes made in other tabs. */
export function subscribeToStore(listener: () => void): () => void {
  const stop = subscribe(listener);
  window.addEventListener("storage", listener);
  return () => {
    stop();
    window.removeEventListener("storage", listener);
  };
}

/** What the browser remembers under a key, or null when nothing is kept or storage is unavailable. */
export function readStored(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return memory.get(key) ?? null;
  }
}

/** Remembers a value, or forgets the key when given null, and tells everything listening. */
export function writeStored(key: string, value: string | null): void {
  memory.set(key, value);
  try {
    if (value === null) window.localStorage.removeItem(key);
    else window.localStorage.setItem(key, value);
  } catch {
    // Storage is unavailable (private mode): the copy in memory keeps the change for this visit.
  }
  emit();
}

/** A remembered size in pixels, kept within its limits; the default when nothing usable is kept. */
export function storedSize(
  stored: string | null,
  limits: { min: number; max: number; default: number },
): number {
  const parsed = Number(stored);
  return Number.isFinite(parsed) && parsed > 0
    ? Math.min(limits.max, Math.max(limits.min, parsed))
    : limits.default;
}
