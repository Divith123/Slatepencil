import { useCallback, useEffect, useRef, useState } from "react";

/**
 * A list that belongs to a tab: read when the tab first opens, and kept in step with what the
 * person does in it (`replace`, `drop`, `add`) without asking the server again.
 */
export function useCollection<T extends { id: string }>(read: () => Promise<T[]>) {
  const [items, setItems] = useState<T[]>([]);
  const [status, setStatus] = useState<"loading" | "ready" | "failed">("loading");
  const [error, setError] = useState<string | null>(null);

  const reader = useRef(read);
  useEffect(() => {
    reader.current = read;
  });

  const load = useCallback(async () => {
    try {
      setItems(await reader.current());
      setError(null);
      setStatus("ready");
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : "That could not be loaded.");
      setStatus("failed");
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  return {
    items,
    status,
    error,
    reload: load,
    replace: (next: T) =>
      setItems((current) => current.map((item) => (item.id === next.id ? next : item))),
    drop: (id: string) => setItems((current) => current.filter((item) => item.id !== id)),
    add: (next: T) => setItems((current) => [next, ...current]),
    setItems,
  };
}
