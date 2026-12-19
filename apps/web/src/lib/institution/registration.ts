import type { InstitutionType } from "./kinds.js";

/**
 * What an institution is registered as, beyond its name and address: the number a government
 * knows it by, the levels it teaches, how it counts a course's weight, and how it divides the
 * year. What applies depends on the type of institution and the country, so the question a school
 * in India is asked is not the one a university in England is asked. This file holds those
 * answers; the screens and the server only ask for what is listed here.
 */
export interface Registration {
  /** The number the government's education registry knows it by. */
  governmentId: string;
  /** The levels it teaches, as `LEVELS` lists them. */
  levels: string[];
  /** How a course is weighed, as `CREDIT_SYSTEMS` lists them; empty where it does not apply. */
  creditSystem: string;
  /** How the year is divided, as `TERM_SYSTEMS` lists them. */
  termSystem: string;
}

export const EMPTY_REGISTRATION: Registration = {
  governmentId: "",
  levels: [],
  creditSystem: "",
  termSystem: "",
};

interface Choice {
  id: string;
  label: string;
}

/** The stages of education, after the international classification, in plain words. */
const ALL_LEVELS: readonly Choice[] = [
  { id: "early", label: "Early years (before primary)" },
  { id: "primary", label: "Primary" },
  { id: "lower-secondary", label: "Lower secondary" },
  { id: "upper-secondary", label: "Upper secondary" },
  { id: "post-secondary", label: "Post-secondary, not a degree" },
  { id: "short-cycle", label: "Short-cycle: diploma or associate degree" },
  { id: "bachelor", label: "Bachelor's" },
  { id: "master", label: "Master's" },
  { id: "doctoral", label: "Doctoral" },
];

const LEVELS_BY_TYPE: Record<InstitutionType, readonly string[]> = {
  school: ["early", "primary", "lower-secondary", "upper-secondary"],
  college: ["upper-secondary", "post-secondary", "short-cycle", "bachelor", "master"],
  university: ["bachelor", "master", "doctoral", "short-cycle"],
  training: ["post-secondary", "short-cycle"],
  other: [],
};

/** The levels worth asking an institution of this type about. Empty where the question makes no sense. */
export function levelsFor(type: InstitutionType): readonly Choice[] {
  return LEVELS_BY_TYPE[type].flatMap((id) => ALL_LEVELS.filter((level) => level.id === id));
}

export const CREDIT_SYSTEMS: readonly Choice[] = [
  { id: "none", label: "No credits, courses are just passed" },
  { id: "credits", label: "Credits per course" },
  { id: "ects", label: "ECTS credits" },
  { id: "credit-hours", label: "Credit hours" },
];

/** Only a degree-awarding place weighs courses; for a school the question is noise. */
export const usesCredits = (type: InstitutionType): boolean =>
  type === "college" || type === "university";

const CREDIT_HOURS = new Set(["US", "CA"]);
const ECTS = new Set([
  "AT",
  "BE",
  "BG",
  "CH",
  "CY",
  "CZ",
  "DE",
  "DK",
  "EE",
  "ES",
  "FI",
  "FR",
  "GR",
  "HR",
  "HU",
  "IE",
  "IS",
  "IT",
  "LT",
  "LU",
  "LV",
  "MT",
  "NL",
  "NO",
  "PL",
  "PT",
  "RO",
  "SE",
  "SI",
  "SK",
]);

/** How a degree-awarding place usually weighs a course in this country; empty where the question does not apply. */
export function defaultCreditSystem(type: InstitutionType | null, country: string): string {
  if (!type || !usesCredits(type)) return "";
  const code = country.toUpperCase();
  if (CREDIT_HOURS.has(code)) return "credit-hours";
  if (ECTS.has(code)) return "ects";
  return "credits";
}

export const TERM_SYSTEMS: readonly (Choice & { word: string })[] = [
  { id: "annual", label: "One year at a time", word: "Year" },
  { id: "term", label: "Terms, usually three a year", word: "Term" },
  { id: "semester", label: "Two semesters a year", word: "Semester" },
  { id: "trimester", label: "Three trimesters a year", word: "Trimester" },
  { id: "quarter", label: "Four quarters a year", word: "Quarter" },
  { id: "module", label: "Courses or modules, each with its own dates", word: "Course" },
];

const isTermSystem = (value: string): boolean => TERM_SYSTEMS.some((item) => item.id === value);

/** How the year is usually divided for this kind of place in this country. */
export function defaultTermSystem(type: InstitutionType | null, country: string): string {
  const code = country.toUpperCase();
  switch (type) {
    case "school":
      return code === "US" ? "semester" : "term";
    case "college":
    case "university":
      return code === "GB" ? "term" : "semester";
    case "training":
      return "module";
    default:
      return "annual";
  }
}

/** The identifier a government registry gives an institution here, how it is written, and what to call it. */
export interface GovernmentIdRule {
  label: string;
  placeholder: string;
  pattern: RegExp;
  /** What is wrong, in a few words, when the pattern does not match. */
  message: string;
}

const RULES: Record<string, Partial<Record<InstitutionType, GovernmentIdRule>>> = {
  IN: {
    school: {
      label: "UDISE+ code",
      placeholder: "11 digits, e.g. 29010100101",
      pattern: /^\d{11}$/,
      message: "A UDISE+ code is 11 digits.",
    },
    college: {
      label: "AISHE code",
      placeholder: "e.g. C-12345",
      pattern: /^[CUS]-\d{1,6}$/i,
      message: "An AISHE code is a letter C, U or S, a hyphen and a number, like C-12345.",
    },
    university: {
      label: "AISHE code",
      placeholder: "e.g. U-0123",
      pattern: /^[CUS]-\d{1,6}$/i,
      message: "An AISHE code is a letter C, U or S, a hyphen and a number, like U-0123.",
    },
  },
  GB: {
    school: {
      label: "DfE URN",
      placeholder: "6 digits, e.g. 100000",
      pattern: /^\d{6}$/,
      message: "A URN is 6 digits.",
    },
    college: {
      label: "UKPRN",
      placeholder: "8 digits, e.g. 10000001",
      pattern: /^\d{8}$/,
      message: "A UKPRN is 8 digits.",
    },
    university: {
      label: "UKPRN",
      placeholder: "8 digits, e.g. 10000001",
      pattern: /^\d{8}$/,
      message: "A UKPRN is 8 digits.",
    },
    training: {
      label: "UKPRN",
      placeholder: "8 digits, e.g. 10000001",
      pattern: /^\d{8}$/,
      message: "A UKPRN is 8 digits.",
    },
  },
  US: {
    school: {
      label: "NCES school ID",
      placeholder: "e.g. 360007702877",
      pattern: /^\d{8,12}$/,
      message: "An NCES school ID is 8 to 12 digits.",
    },
    college: {
      label: "IPEDS UnitID",
      placeholder: "6 digits, e.g. 190150",
      pattern: /^\d{6}$/,
      message: "An IPEDS UnitID is 6 digits.",
    },
    university: {
      label: "IPEDS UnitID",
      placeholder: "6 digits, e.g. 190150",
      pattern: /^\d{6}$/,
      message: "An IPEDS UnitID is 6 digits.",
    },
  },
  AU: {
    college: {
      label: "CRICOS provider code",
      placeholder: "e.g. 00001K",
      pattern: /^\d{5}[A-Z]$/i,
      message: "A CRICOS provider code is 5 digits and a letter.",
    },
    university: {
      label: "CRICOS provider code",
      placeholder: "e.g. 00001K",
      pattern: /^\d{5}[A-Z]$/i,
      message: "A CRICOS provider code is 5 digits and a letter.",
    },
    training: {
      label: "CRICOS provider code",
      placeholder: "e.g. 00001K",
      pattern: /^\d{5}[A-Z]$/i,
      message: "A CRICOS provider code is 5 digits and a letter.",
    },
  },
};

const SINGAPORE_UEN: GovernmentIdRule = {
  label: "UEN",
  placeholder: "e.g. 201912345A",
  pattern: /^[0-9A-Z]{9,10}$/i,
  message: "A UEN is 9 or 10 letters and numbers.",
};

/** The rule for the government's own number, or null where none is asked for (the generic registration number still is). */
export function governmentIdRule(
  type: InstitutionType | null,
  country: string,
): GovernmentIdRule | null {
  if (!type || type === "other") return null;
  const code = country.toUpperCase();
  if (code === "SG") return SINGAPORE_UEN;
  return RULES[code]?.[type] ?? null;
}

/** What the board and affiliation number mean for this kind of place, since a school's board is not a university's regulator. */
export interface AffiliationWords {
  board: { label: string; placeholder: string };
  number: { label: string; placeholder: string };
}

export function affiliationWords(type: InstitutionType | null): AffiliationWords {
  switch (type) {
    case "school":
      return {
        board: { label: "Board it follows", placeholder: "e.g. CBSE, ICSE, a state board" },
        number: { label: "Board affiliation number", placeholder: "e.g. 1930123" },
      };
    case "college":
      return {
        board: {
          label: "University it is affiliated to, or its approving body",
          placeholder: "e.g. University of Mumbai, AICTE",
        },
        number: { label: "Affiliation or approval number", placeholder: "e.g. F.No. 12-34/2020" },
      };
    case "university":
      return {
        board: {
          label: "Regulator or accreditor",
          placeholder: "e.g. UGC, Office for Students, a regional accreditor",
        },
        number: { label: "Approval or accreditation number", placeholder: "e.g. F.9-12/2019" },
      };
    case "training":
      return {
        board: {
          label: "Accredited by",
          placeholder: "e.g. NSDC, SkillsFuture, City & Guilds",
        },
        number: { label: "Accreditation number", placeholder: "e.g. TP-2024-0042" },
      };
    default:
      return {
        board: { label: "Registered with", placeholder: "e.g. the charity commission" },
        number: { label: "Registration reference", placeholder: "e.g. 123456" },
      };
  }
}

/**
 * The answers to keep for this institution: what does not apply to its type is dropped, a level
 * that its type does not offer is dropped, and the year's division falls back to the usual one so
 * it is never left blank.
 */
export function effectiveRegistration(
  registration: Registration,
  type: InstitutionType | null,
  country: string,
): Registration {
  const offered = type ? levelsFor(type).map((level) => level.id) : [];
  const credits = type && usesCredits(type);
  return {
    governmentId: governmentIdRule(type, country) ? registration.governmentId.trim() : "",
    levels: registration.levels.filter((level) => offered.includes(level)),
    creditSystem:
      credits && CREDIT_SYSTEMS.some((item) => item.id === registration.creditSystem)
        ? registration.creditSystem
        : defaultCreditSystem(type, country),
    termSystem: isTermSystem(registration.termSystem)
      ? registration.termSystem
      : defaultTermSystem(type, country),
  };
}

/** What is wrong with the answers, by field; empty when all is well. */
export function validateRegistration(
  registration: Registration,
  type: InstitutionType | null,
  country: string,
): Record<string, string> {
  const errors: Record<string, string> = {};
  const rule = governmentIdRule(type, country);
  const id = registration.governmentId.trim();
  if (rule && id !== "" && !rule.pattern.test(id)) errors.governmentId = rule.message;
  return errors;
}

/** A value that is one of the allowed choices, or empty. */
const pick = (allowed: (value: string) => boolean, raw: unknown): string =>
  typeof raw === "string" && allowed(raw) ? raw : "";

/** Registry numbers are letters, digits and a few separators; nothing else belongs in one. */
const GOVERNMENT_ID_RE = /^[A-Za-z0-9][A-Za-z0-9 ./-]{0,39}$/;

const LEVEL_IDS = new Set(ALL_LEVELS.map((level) => level.id));
const CREDIT_IDS = new Set(CREDIT_SYSTEMS.map((system) => system.id));

/**
 * The answers in a request, reduced to what is valid: a value that is not one of the choices above
 * becomes empty. The server keeps only these, so a saved answer is always one the screens can show.
 */
export function sanitizeRegistration(value: unknown): Registration {
  if (typeof value !== "object" || value === null) return EMPTY_REGISTRATION;
  const given = value as Record<string, unknown>;
  const id = typeof given.governmentId === "string" ? given.governmentId.trim() : "";
  const levels = Array.isArray(given.levels)
    ? [...new Set(given.levels.filter((level): level is string => typeof level === "string"))]
    : [];
  return {
    governmentId: GOVERNMENT_ID_RE.test(id) ? id : "",
    levels: levels.filter((level) => LEVEL_IDS.has(level)),
    creditSystem: pick((raw) => CREDIT_IDS.has(raw), given.creditSystem),
    termSystem: pick(isTermSystem, given.termSystem),
  };
}

/** What is wrong with a registration that was sent, for the person to fix; the rest is simply dropped. */
export function registrationProblems(value: unknown): string[] {
  if (typeof value !== "object" || value === null) return [];
  const id = (value as Record<string, unknown>).governmentId;
  if (typeof id === "string" && id.trim() !== "" && !GOVERNMENT_ID_RE.test(id.trim())) {
    return ["The registration number has characters it cannot hold."];
  }
  return [];
}

/** Reads what was saved, ignoring anything that is not what it expects. */
export function readRegistration(value: unknown): Registration {
  if (typeof value !== "object" || value === null) return EMPTY_REGISTRATION;
  const saved = value as Record<string, unknown>;
  return {
    governmentId: typeof saved.governmentId === "string" ? saved.governmentId : "",
    levels: Array.isArray(saved.levels)
      ? saved.levels.filter((level): level is string => typeof level === "string")
      : [],
    creditSystem: typeof saved.creditSystem === "string" ? saved.creditSystem : "",
    termSystem: typeof saved.termSystem === "string" ? saved.termSystem : "",
  };
}
