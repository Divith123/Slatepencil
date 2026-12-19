import type { InstitutionForm } from "../_components/types";

interface Saved {
  step: number;
  form: Partial<InstitutionForm>;
  /** Whether the person has picked the working days, or they are still the suggestion. */
  weekChosen: boolean;
}

export function readSaved(storageKey: string): Saved | null {
  if (typeof window === "undefined") return null;
  try {
    const raw = window.sessionStorage.getItem(storageKey);
    if (raw === null) return null;
    const parsed = JSON.parse(raw) as Partial<Saved>;
    if (typeof parsed.step !== "number" || !parsed.form || typeof parsed.form !== "object") {
      return null;
    }
    return { step: parsed.step, form: parsed.form, weekChosen: parsed.weekChosen === true };
  } catch {
    return null;
  }
}
