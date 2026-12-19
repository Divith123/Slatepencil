import { termsFor } from "@/lib/institution/terms";
import { type InstitutionType } from "@/lib/institution";

import { NAV_AREAS } from "./areas";
import { visibleSections, type NavMode } from "./visibility/visible-sections";

export const TYPES: InstitutionType[] = ["school", "college", "university", "training", "other"];

/** The rows of every area for one kind of institution, with every permission. */
export function rows(
  type: InstitutionType,
  kind: string,
  mode: NavMode,
  capabilities: readonly string[] = [],
  can: (permission: string) => boolean = () => true,
  owner = true,
) {
  const terms = termsFor({ type, kind, countryCode: "" });
  const who = { terms, kind, capabilities, can, owner };
  return NAV_AREAS.flatMap((area) =>
    visibleSections(area, who, mode).flatMap((section) => section.entries),
  );
}
export const labels = (
  type: InstitutionType,
  kind: string,
  mode: NavMode,
  caps: readonly string[] = [],
) => rows(type, kind, mode, caps).map((entry) => entry.label);
