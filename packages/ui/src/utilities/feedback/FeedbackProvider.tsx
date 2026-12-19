"use client";

import {
  createContext,
  use,
  useEffect,
  useEffectEvent,
  useRef,
  useMemo,
  useCallback,
  useState,
  type ReactNode,
} from "react";

const STORAGE_KEY = "slatepencil-sounds-v1";
const SoundContext = createContext<{
  enabled: boolean;
  setEnabled: (enabled: boolean) => void;
} | null>(null);

export function FeedbackProvider({ children }: { children: ReactNode }) {
  const [enabled, setEnabled] = useState(true);
  const [restored, setRestored] = useState(false);
  const engine = useRef<typeof import("@foleyjs/core") | null>(null);
  const configure = useEffectEvent((foley: typeof import("@foleyjs/core")) => {
    foley.set({ muted: !enabled, volume: 0.12, theme: "soft" });
  });

  useEffect(() => {
    try {
      setEnabled(localStorage.getItem(STORAGE_KEY) !== "off");
    } catch {
      setEnabled(true);
    }
    setRestored(true);
  }, []);

  useEffect(() => {
    if (!restored) return;
    let active = true;
    let disconnect: (() => void) | undefined;
    void import("@foleyjs/core")
      .then((foley) => {
        if (!active) return;
        engine.current = foley;
        configure(foley);
        foley.bind();
        disconnect = foley.observe();
      })
      .catch((failure: unknown) => console.error("UI sounds could not be loaded", failure));
    return () => {
      active = false;
      disconnect?.();
      engine.current?.set({ muted: true });
      engine.current = null;
    };
  }, [restored]);

  useEffect(() => {
    engine.current?.set({ muted: !enabled });
  }, [enabled]);

  const changeEnabled = useCallback((next: boolean) => {
    setEnabled(next);
    try {
      localStorage.setItem(STORAGE_KEY, next ? "on" : "off");
    } catch {
      // The preference still applies when browser storage is unavailable.
    }
  }, []);
  const value = useMemo(() => ({ enabled, setEnabled: changeEnabled }), [enabled, changeEnabled]);

  return <SoundContext value={value}>{children}</SoundContext>;
}

export function useSoundPreference() {
  const value = use(SoundContext);
  if (!value) throw new Error("useSoundPreference requires FeedbackProvider");
  return value;
}
