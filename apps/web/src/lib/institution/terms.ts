import { profileOf, vocabularyFor } from "./vocabulary/resolve.js";
import type { Terms } from "./vocabulary/types.js";

/**
 * What an institution calls things, from what it answered at onboarding. Anything not answered
 * falls back to a school, the commonest institution, in international English.
 */
export function termsFor(institution: {
  type?: string | null;
  kind?: string | null;
  countryCode?: string | null;
  termSystem?: string | null;
  levels?: readonly string[] | null;
}): Terms {
  return vocabularyFor(profileOf(institution));
}

/** The words of a saved institution row, as the API and the web read it from the database. */
export function termsOfWorkspace(row: {
  type?: string | null;
  institutionKind?: string | null;
  countryCode?: string | null;
  registration?: unknown;
}): Terms {
  const registration =
    typeof row.registration === "object" && row.registration !== null
      ? (row.registration as { termSystem?: unknown; levels?: unknown })
      : {};
  return termsFor({
    type: row.type,
    kind: row.institutionKind,
    countryCode: row.countryCode,
    termSystem: typeof registration.termSystem === "string" ? registration.termSystem : "",
    levels: Array.isArray(registration.levels)
      ? registration.levels.filter((level): level is string => typeof level === "string")
      : [],
  });
}

export { counted, lower, phrase, withArticle } from "./vocabulary/phrase.js";
export type { Noun, Terms } from "./vocabulary/types.js";
