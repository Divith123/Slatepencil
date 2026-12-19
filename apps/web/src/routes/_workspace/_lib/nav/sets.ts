import type { InstitutionType } from "@/lib/institution";

/** Types that give a module without being asked: the spec's trees (section 5), type by type. */
export const SCHOOLING: readonly InstitutionType[] = ["school", "college", "university"];
export const HIGHER: readonly InstitutionType[] = ["college", "university"];
export const TAUGHT: readonly InstitutionType[] = ["school", "college", "university", "training"];
export const WITH_CAREERS: readonly InstitutionType[] = ["college", "university", "training"];

/** Kinds that teach at a distance: no hostel, no buses unless an institution opts in (spec 6). */
export const DISTANCE_KINDS: readonly string[] = ["open-university"];
