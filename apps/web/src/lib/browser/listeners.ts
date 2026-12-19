/**
 * The subscribe half of a module-level store for `useSyncExternalStore`: listeners come and go,
 * and `emit` tells them all to read the store again.
 */
export function createListeners() {
  const listeners = new Set<() => void>();

  return {
    subscribe: (listener: () => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    emit: () => {
      for (const listener of listeners) listener();
    },
  };
}
