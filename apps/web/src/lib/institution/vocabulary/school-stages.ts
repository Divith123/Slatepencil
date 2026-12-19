import type { InstitutionProfile, SchoolStage, StageId } from "./types.js";

/** The stages each kind of school runs; a kind not listed runs them all. */
const STAGES_OF_KIND: Record<string, readonly StageId[]> = {
  preschool: ["pre-primary"],
  primary: ["pre-primary", "primary"],
  secondary: ["middle", "secondary", "senior-secondary"],
  "junior-college": ["senior-secondary"],
};

/** The stages that teach each registration level (`levelsFor`). */
const STAGES_OF_LEVEL: Record<string, readonly StageId[]> = {
  early: ["pre-primary"],
  primary: ["primary"],
  "lower-secondary": ["middle", "secondary"],
  "upper-secondary": ["secondary", "senior-secondary"],
};

/**
 * The stages one institution runs, of those its country lays out: the levels it said it teaches,
 * else what its kind runs. An answer that would leave nothing is ignored, so there is always a list.
 */
export function stagesFor(profile: InstitutionProfile, all: readonly SchoolStage[]): SchoolStage[] {
  const byLevel = new Set(profile.levels.flatMap((level) => STAGES_OF_LEVEL[level] ?? []));
  const byKind = STAGES_OF_KIND[profile.kind];
  const keep = (wanted: ReadonlySet<StageId> | readonly StageId[] | undefined) => {
    if (!wanted) return [];
    const ids = new Set(wanted);
    return all.filter((stage) => ids.has(stage.id));
  };
  const levelled = keep(byLevel.size > 0 ? byLevel : undefined);
  if (levelled.length > 0) return levelled;
  const kinded = keep(byKind);
  return kinded.length > 0 ? kinded : [...all];
}
