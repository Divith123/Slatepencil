import { useEffect, useState } from "react";

import { FINISH_HOLD_MS, SHOW_AFTER_MS, loadingProgress } from "./loading-progress";

const TICK_MS = 100;

export type LoaderState = { phase: "hidden" | "loading" | "finishing"; value: number };

export function useLoader(busy: boolean): LoaderState {
  const [state, setState] = useState<LoaderState>({ phase: "hidden", value: 0 });

  useEffect(() => {
    if (!busy) {
      setState((now) => (now.phase === "loading" ? { phase: "finishing", value: 100 } : now));
      return undefined;
    }
    const startedAt = performance.now();
    const timer = setInterval(() => {
      const elapsed = performance.now() - startedAt - SHOW_AFTER_MS;
      if (elapsed < 0) return;
      const value = loadingProgress(elapsed);
      setState((now) =>
        now.phase === "loading" && now.value === value ? now : { phase: "loading", value },
      );
    }, TICK_MS);
    return () => clearInterval(timer);
  }, [busy]);

  useEffect(() => {
    if (state.phase !== "finishing") return undefined;
    const timer = setTimeout(() => setState({ phase: "hidden", value: 0 }), FINISH_HOLD_MS);
    return () => clearTimeout(timer);
  }, [state.phase]);

  return state;
}
