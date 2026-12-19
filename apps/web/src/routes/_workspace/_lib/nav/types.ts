import type { IconComponent } from "@repo/ui";

import type { InstitutionType } from "@/lib/institution";
import type { Terms } from "@/lib/institution/terms";

/**
 * Where a destination stands (master spec 11.4). A row with a page is `ready`; a row without one is
 * `planned`. The other states are named so nothing has to be renamed later.
 * FUTURE(spec 11.4, 12.1): `pilot` needs per-institution opt-in flags, `partial` needs a per-subpage
 * breakdown, `maintenance` needs a status centre. Until those exist nothing sets these states, and
 * the evaluator treats them as not shown in the daily navigation.
 */
export type FeatureState = "planned" | "pilot" | "partial" | "ready" | "maintenance" | "retired";

/**
 * How private the records behind a row are (spec 12.1 `sensitiveDataClass`).
 * FUTURE(spec 7.3): field-level grants such as `student.health.read` or `safeguarding.case.read` do
 * not exist in the API yet. This marks which rows will need them, so the sidebar, search and AI can
 * all leave the records out by the same rule once they do.
 */
type SensitiveClass = "personal" | "financial" | "health" | "safeguarding";

/**
 * The capabilities an institution can have (spec 6). Nothing is on because a kind sounds like it
 * should have it; a sensitive one is never implied.
 * FUTURE(spec 6, 12.5 check G): there is no place yet where an institution declares the ones it has
 * switched on (no column, no settings page), so only those a kind implies are known. Adding one needs
 * a stored setting and a Settings page, which is a schema change the spec says to approve separately.
 */

export type Capability =
  | "minors"
  | "guardians"
  | "boarding"
  | "transport"
  | "meals"
  | "library"
  | "sports"
  | "lab"
  | "gate"
  | "online_learning"
  | "credit_registration"
  | "research"
  | "placements"
  | "internships"
  | "financial_aid"
  | "payroll"
  | "procurement"
  | "multisite"
  | "compliance_pack"
  | "counselling"
  | "safeguarding"
  | "learning_support"
  | "certificate_issuance"
  | "messaging"
  | "custom_forms"
  | "open_admissions"
  | "rolling_cohorts"
  | "competency_assessment"
  | "external_exams"
  | "digital_credentials"
  | "accounting"
  | "alumni"
  | "conduct"
  | "facilities"
  | "homework"
  | "inventory";

/**
 * One destination in the navigation (master spec 12.1 `NavDefinition`). It is a row in the panel.
 * Without an `href` the module is on the roadmap: it is not built, and the daily navigation never
 * shows it (spec 11.4); the Roadmap lists it for those allowed to plan.
 */
export interface NavEntry {
  /** Stable, never translated, never reused: bookmarks, favourites and tests refer to it (spec 12.3). */
  id: string;
  label: string | ((terms: Terms) => string);
  icon: IconComponent;
  href?: string;
  /** Where it stands. Left out, it is `ready` when it has a page and `planned` when it has none. */
  state?: FeatureState;
  /**
   * The types of institution that have this module without asking. Left out, every one does. A type
   * that is in neither this list nor `optionalFor` does not have the module at all.
   */
  types?: readonly InstitutionType[];
  /**
   * The types that can switch the module on by declaring its `capability`. The Roadmap lists it for
   * them as optional; it reaches their daily navigation only once they have the capability.
   */
  optionalFor?: readonly InstitutionType[];
  /** The capability that switches an optional module on. */
  capability?: Capability;
  /** Kinds of institution that do not have the module even though their type does. */
  exceptKinds?: readonly string[];
  /** Numbers of the ROADMAP.md modules this entry stands for. Rows the spec adds have none. */
  modules?: readonly number[];
  /** Permission needed to see a built module. Left out when everyone signed in may open it. */
  permission?: string;
  /** Only the person who founded the institution sees it. */
  owner?: boolean;
  /** How private the records behind it are. */
  sensitive?: SensitiveClass;
  /** Extra path prefixes that count as this entry being open. */
  alsoMatches?: readonly string[];
}

interface NavSection {
  title: string;
  entries: readonly NavEntry[];
}

export type AreaId =
  "home" | "people" | "academics" | "finance" | "campus" | "engage" | "admin" | "ai";

/** One icon on the rail, with the panel of modules it opens. */
export interface NavArea {
  id: Exclude<AreaId, "ai">;
  /** One short word: it sits under the icon on the rail. */
  label: string;
  /** A different word for some kinds of institution. */
  labelByType?: Partial<Record<InstitutionType, string>>;
  icon: IconComponent;
  sections: readonly NavSection[];
}

/** The state of an entry: what it says, or `ready` when it has a page and `planned` when it has not. */
export const stateOf = (entry: Pick<NavEntry, "state" | "href">): FeatureState =>
  entry.state ?? (entry.href === undefined ? "planned" : "ready");
