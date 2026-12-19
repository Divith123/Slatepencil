import { createContext, use, useEffect, useMemo, useState, type ReactNode } from "react";

import { ThemeProvider as ThemeColorSchemeProvider, ToastProvider, Toaster } from "@repo/ui";

import { FeedbackProvider } from "@repo/ui/utilities";

import { THEME_STORAGE_KEY } from "./theme-script";

/**
 * The product's colour-scheme preference: "system" follows the OS and is the
 * default. Rendering itself is driven by the package's ThemeProvider — all
 * this does is persist the choice and keep the `light`/`dark` scheme class on
 * <html> in step with it.
 */
export type ThemePreference = "system" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";

function isThemePreference(value: unknown): value is ThemePreference {
  return value === "system" || value === "light" || value === "dark";
}

function readPreference(): ThemePreference {
  if (typeof window === "undefined") return "system";
  try {
    const stored = window.localStorage.getItem(THEME_STORAGE_KEY);
    return isThemePreference(stored) ? stored : "system";
  } catch {
    return "system";
  }
}

function writePreference(preference: ThemePreference): void {
  try {
    window.localStorage.setItem(THEME_STORAGE_KEY, preference);
  } catch {
    // Private browsing can refuse writes; the choice still applies this session.
  }
}

function systemTheme(): ResolvedTheme {
  if (typeof window === "undefined" || !window.matchMedia) return "light";
  return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

interface ThemeScopeValue {
  /** What the user picked: "system" follows the OS, and is the default. */
  preference: ThemePreference;
  /** What is actually painted right now. */
  resolved: ResolvedTheme;
  setPreference: (preference: ThemePreference) => void;
}

const ThemeScopeContext = createContext<ThemeScopeValue | null>(null);

/** Colour-scheme preference + theme configuration for the whole product. */
export function ThemeProvider({ children }: { children: ReactNode }) {
  const [preference, setPreferenceState] = useState<ThemePreference>(() => readPreference());
  const [systemDark, setSystemDark] = useState<boolean>(() => systemTheme() === "dark");

  useEffect(() => {
    if (!window.matchMedia) return;
    const query = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = (event: MediaQueryListEvent) => setSystemDark(event.matches);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);

  const resolved = useMemo<ResolvedTheme>(
    () => (preference === "system" ? (systemDark ? "dark" : "light") : preference),
    [preference, systemDark],
  );

  const value = useMemo<ThemeScopeValue>(
    () => ({
      preference,
      resolved,
      setPreference: (next) => {
        writePreference(next);
        setPreferenceState(next);
      },
    }),
    [preference, resolved],
  );

  return (
    <ThemeScopeContext value={value}>
      <ThemeColorSchemeProvider colorScheme={resolved}>
        <ToastProvider>
          <FeedbackProvider>
            {children}
            <Toaster />
          </FeedbackProvider>
        </ToastProvider>
      </ThemeColorSchemeProvider>
    </ThemeScopeContext>
  );
}

export function useThemePreference(): ThemeScopeValue {
  const value = use(ThemeScopeContext);
  if (!value) throw new Error("useThemePreference must be used inside ThemeProvider");
  return value;
}
