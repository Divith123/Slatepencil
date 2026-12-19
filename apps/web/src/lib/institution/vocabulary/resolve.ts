import { isInstitutionType, kindOr, type InstitutionType } from "../kinds.js";
import { ENGLISH } from "./en/index.js";
import { stagesFor } from "./school-stages.js";
import type { InstitutionProfile, Match, Rule, Terms, TermsPatch } from "./types.js";

/**
 * How much each condition counts when two rules set the same word: the more a rule says about the
 * institution, the more it wins. A registration answer the institution gave beats a guess from its
 * kind, a kind beats a country, a country beats the bare type. Ties keep the order rules are listed.
 */
const WEIGHT: Record<keyof Match, number> = {
  type: 1,
  country: 2,
  kind: 4,
  level: 4,
  termSystem: 8,
};

const specificity = (match: Match): number =>
  (Object.keys(match) as (keyof Match)[]).reduce((sum, key) => sum + WEIGHT[key], 0);

/** The words of each language. Only English is written; any other locale reads English until it is. */
const LOCALES: Record<string, { base: Omit<Terms, "type" | "kind">; rules: readonly Rule[] }> = {
  en: ENGLISH,
};

export function matches(match: Match, profile: InstitutionProfile): boolean {
  if (match.type && !match.type.includes(profile.type)) return false;
  if (match.kind && !match.kind.includes(profile.kind)) return false;
  if (match.country && !match.country.includes(profile.country)) return false;
  if (match.termSystem && !match.termSystem.includes(profile.termSystem)) return false;
  if (match.level && !match.level.some((level) => profile.levels.includes(level))) return false;
  return true;
}

function apply(terms: Terms, patch: TermsPatch): Terms {
  const { modules, ...words } = patch;
  return { ...terms, ...words, modules: { ...terms.modules, ...modules } };
}

/** The rules that apply to an institution, in the order they are applied: the weakest first. */
export function rulesFor(profile: InstitutionProfile, locale = "en"): Rule[] {
  const { rules } = LOCALES[locale] ?? ENGLISH;
  return rules
    .map((rule, index) => ({ rule, index, weight: specificity(rule.when) }))
    .filter(({ rule }) => matches(rule.when, profile))
    .toSorted((a, b) => a.weight - b.weight || a.index - b.index)
    .map(({ rule }) => rule);
}

/**
 * Everything this institution calls by its own word: the base words, then each rule that applies,
 * then `overrides`, the words an institution chose for itself.
 */
export function vocabularyFor(
  profile: InstitutionProfile,
  options: {
    locale?: string;
    overrides?: TermsPatch;
    /** A rule to leave out, so a test can show what that rule changes. */
    without?: Rule;
  } = {},
): Terms {
  const { base } = LOCALES[options.locale ?? "en"] ?? ENGLISH;
  const start: Terms = {
    ...base,
    modules: { ...base.modules },
    type: profile.type,
    kind: profile.kind,
  };
  const resolved = rulesFor(profile, options.locale)
    .filter((rule) => rule !== options.without)
    .reduce((terms, rule) => apply(terms, rule.set), start);
  const own = options.overrides ? apply(resolved, options.overrides) : resolved;
  return { ...own, schoolStages: stagesFor(profile, own.schoolStages) };
}

/** What the words depend on, read from anything that holds an institution's answers. */
export function profileOf(institution: {
  type?: string | null;
  kind?: string | null;
  countryCode?: string | null;
  termSystem?: string | null;
  levels?: readonly string[] | null;
}): InstitutionProfile {
  const type: InstitutionType = isInstitutionType(institution.type) ? institution.type : "school";
  return {
    type,
    kind: kindOr(type, institution.kind),
    country: (institution.countryCode ?? "").trim().toUpperCase(),
    termSystem: institution.termSystem ?? "",
    levels: institution.levels ?? [],
  };
}
