/**
 * What kind of institution this is, and so which words it uses. Education is the same job everywhere
 * (people, in groups, taught by staff) but the names differ: a class in India is a grade in the United
 * States and a year in England; a college has programmes where a school has classes; a coaching
 * centre has batches. The product keeps one set of records and says them in the institution's words.
 *
 * Two answers decide it: the type (school, college, university, training provider, other) and, under
 * it, a kind that is a plain-language description of what the institution is. The country settles
 * what is a matter of local custom.
 */

export const INSTITUTION_TYPES = ["school", "college", "university", "training", "other"] as const;

export type InstitutionType = (typeof INSTITUTION_TYPES)[number];

export const isInstitutionType = (value: unknown): value is InstitutionType =>
  (INSTITUTION_TYPES as readonly unknown[]).includes(value);

export interface KindOption {
  id: string;
  label: string;
  /** A few words for a list or a menu, where the full label would not fit. */
  short: string;
  /** One line that tells two neighbouring kinds apart. */
  hint: string;
}

/** The kinds under each type, the usual one first. A type with one kind needs no second question. */
export const KINDS: Record<InstitutionType, readonly KindOption[]> = {
  school: [
    {
      id: "k12",
      label: "School",
      short: "School",
      hint: "Primary and secondary, up to the last school year",
    },
    {
      id: "primary",
      label: "Primary or elementary school",
      short: "Primary school",
      hint: "The early years of school only",
    },
    {
      id: "secondary",
      label: "Secondary or high school",
      short: "Secondary school",
      hint: "The later years of school only",
    },
    {
      id: "preschool",
      label: "Pre-school or kindergarten",
      short: "Pre-school",
      hint: "Nursery, playgroup, montessori or daycare",
    },
    {
      id: "special",
      label: "Special-needs school",
      short: "Special school",
      hint: "Teaches children who need extra support",
    },
    {
      id: "religious",
      label: "Religious school",
      short: "Religious school",
      hint: "Madrasa, gurukul, Sunday school or seminary",
    },
  ],
  college: [
    {
      id: "degree-college",
      label: "Degree college",
      short: "Degree college",
      hint: "Arts, science, commerce, engineering, medical, law and more",
    },
    {
      id: "junior-college",
      label: "Junior college",
      short: "Junior college",
      hint: "Sixth form or pre-university, the last two school years",
    },
    {
      id: "community-college",
      label: "Community or technical college",
      short: "Community college",
      hint: "Two-year, diploma and further-education courses",
    },
    {
      id: "polytechnic",
      label: "Polytechnic, diploma or ITI",
      short: "Polytechnic",
      hint: "Practical diplomas and trades",
    },
  ],
  university: [
    {
      id: "university",
      label: "University",
      short: "University",
      hint: "Teaches its own programmes and awards its own degrees",
    },
    {
      id: "affiliating-university",
      label: "University with affiliated colleges",
      short: "University",
      hint: "Sets the syllabus and awards degrees for colleges",
    },
    {
      id: "open-university",
      label: "Open or distance university",
      short: "Open university",
      hint: "Teaches mostly online or by correspondence",
    },
  ],
  training: [
    {
      id: "coaching",
      label: "Coaching or tuition centre",
      short: "Coaching centre",
      hint: "Exam preparation and extra classes",
    },
    {
      id: "skills",
      label: "Vocational or skills training",
      short: "Skills institute",
      hint: "Job skills, certificates and corporate training",
    },
    {
      id: "language",
      label: "Language school",
      short: "Language school",
      hint: "Teaches languages to children or adults",
    },
    {
      id: "arts-academy",
      label: "Music, dance or arts academy",
      short: "Arts academy",
      hint: "Classes in the arts",
    },
    {
      id: "sports-academy",
      label: "Sports academy",
      short: "Sports academy",
      hint: "Coaching in a sport",
    },
  ],
  other: [
    {
      id: "other",
      label: "Something else",
      short: "Institution",
      hint: "Any other place that teaches",
    },
  ],
};

const TYPE_LABELS: Record<InstitutionType, string> = {
  school: "School",
  college: "College",
  university: "University",
  training: "Training provider",
  other: "Institution",
};

/** What an institution is, in a few words for a menu: its kind when it has one ("Degree college"), else its type. */
export function describeInstitution(type: string | undefined, kind: string | undefined): string {
  if (!isInstitutionType(type)) return "Institution";
  const label = KINDS[type].find((option) => option.id === kind)?.short;
  // A type with one kind ("Something else") reads better as its type.
  return label && KINDS[type].length > 1 ? label : TYPE_LABELS[type];
}

/** The kind that stands for a type when nothing more specific is chosen. */
export function defaultKind(type: InstitutionType): string {
  return KINDS[type][0]?.id ?? "other";
}

export function isKindOf(type: InstitutionType, kind: string): boolean {
  return KINDS[type].some((option) => option.id === kind);
}

/** The kind to use: the one saved if it belongs to the type, otherwise the usual one. */
export function kindOr(type: InstitutionType, kind: string | null | undefined): string {
  return kind && isKindOf(type, kind) ? kind : defaultKind(type);
}

/** The kind to keep from a request: the one sent if it belongs to the type, else the usual one; empty for an unknown type. */
export function readKind(type: unknown, kind: unknown): string {
  if (!isInstitutionType(type)) return "";
  return typeof kind === "string" && isKindOf(type, kind) ? kind : defaultKind(type);
}
