import { createContext, use } from "react";

import { type FormStore } from "./FormStore";

export type FormSettings = {
  store: FormStore;
  layout: "vertical" | "horizontal";
  requiredSymbol: { position: "start" | "end" };
};

export const FormContext = createContext<FormSettings | null>(null);

export function useFormSettings(): FormSettings {
  const value = use(FormContext);
  if (!value) throw new Error("Form parts must be used inside a Form");
  return value;
}
