/**
 * Groups of countries that share a custom in how education is spoken of. A rule names a group
 * instead of listing countries, so a country joins a custom in one place. Codes are ISO 3166-1
 * alpha-2. Sources for each custom are noted on the rules that use it.
 */

/** Spelling: program, center, enrollment, behavior, inquiry. */
export const US_SPELLING = ["US", "PH", "LR"] as const;

/** North America, where "program" is spelt so, though Canada keeps centre and behaviour. */
export const NORTH_AMERICA = ["US", "CA"] as const;

/** Where a message to everyone is an announcement. */
export const SAYS_ANNOUNCEMENT = ["US", "CA", "PH"] as const;

/** South Asia: classes and sections, a principal and a class teacher; marksheets at college. */
export const SOUTH_ASIA = ["IN", "PK", "BD", "NP", "LK", "BT", "MV"] as const;

/** Britain and the countries whose schools follow its words: pupils, forms, headteachers. */
export const BRITAIN = ["GB", "IM", "JE", "GG"] as const;

/** Australia and New Zealand: years, terms, enrolments, a principal. */
export const OCEANIA = ["AU", "NZ"] as const;

/** East Africa: streams, head teachers, three terms, lessons. */
export const EAST_AFRICA = ["KE", "UG", "TZ"] as const;

/** West Africa (anglophone): arms or streams, three terms, matriculation and index numbers. */
export const WEST_AFRICA = ["NG", "GH", "SL", "GM"] as const;

/** The Gulf and Egypt: grades, kindergarten 1 and 2, a principal. */
export const GULF = ["AE", "SA", "QA", "KW", "BH", "OM"] as const;
const MIDDLE_EAST = [...GULF, "EG", "JO"] as const;

/** Where a school year is split into semesters rather than terms (ministry calendars). */
export const SCHOOL_SEMESTERS = ["US", "SA", "QA", "KW", "BH", "OM", "JO"] as const;

/** Schools say "grade" for the year a child is in. */
export const SAYS_GRADE = [
  ...NORTH_AMERICA,
  "PH",
  "ZA",
  "KE",
  "NP",
  "LK",
  ...MIDDLE_EAST,
  "JM",
  "KR",
  "JP",
  "TW",
  "TH",
  "VN",
  "ID",
  "CN",
] as const;

/** Schools say "year". */
export const SAYS_YEAR = [...BRITAIN, ...OCEANIA, "MT", "CY", "MY"] as const;

/** Schools say "level" for a year and "class" for a group in it (Singapore's 3A, Hong Kong's P3B). */
export const SAYS_LEVEL = ["SG", "HK", "MO"] as const;

/** Where higher education names its offering a course, its units units (Australia, Kenya). */
export const COURSE_AND_UNIT = ["AU", "KE"] as const;

/** Where a university's head is a president. */
export const UNIVERSITY_PRESIDENT = [
  ...NORTH_AMERICA,
  "PH",
  "IE",
  "SG",
  "HK",
  ...MIDDLE_EAST,
  "KR",
  "JP",
  "CN",
] as const;

/** British-tradition higher education: transcripts, placements, accommodation, enquiries. */
export const BRITISH_HIGHER = [...BRITAIN, "IE", ...OCEANIA, "ZA"] as const;

/** Where a primary school's head is a head teacher while a secondary school's is a principal. */
export const PRIMARY_HEAD_TEACHER = ["KE", "NG", "MY", "SG", "LK", "PK"] as const;

/** Where a primary school's children are pupils (secondary and all-through schools say students). */
export const PRIMARY_PUPILS = [
  "UG",
  "TZ",
  "NG",
  "GH",
  "SG",
  "MY",
  "HK",
  "IE",
  "ZM",
  "MW",
  "ZW",
] as const;

/** Where a university's unit of study is a module. */
export const SAYS_MODULE = [...BRITAIN, "IE", "ZA"] as const;

/** Where results are set out in a marksheet. */
export const SAYS_MARKSHEET = [...SOUTH_ASIA] as const;

/** Where a university student is known by a matriculation number. */
export const SAYS_MATRIC = ["NG", "MY", "SG", "GM", "SL"] as const;
