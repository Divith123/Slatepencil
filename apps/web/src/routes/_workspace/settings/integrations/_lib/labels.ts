import { API_SCOPES, EVENT_TYPES } from "@/lib/domain/integrations";

/** What a scope allows, in the institution's words once `say` has run over it. */
export const scopeText = (id: string): { label: string; detail: string } =>
  API_SCOPES.find((one) => one.id === id) ?? { label: id, detail: "" };

export const eventText = (id: string): string =>
  EVENT_TYPES.find((one) => one.id === id)?.label ?? id;
