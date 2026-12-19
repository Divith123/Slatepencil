import type { Stage } from "./stages";

/** What the person chose for one stage in the set-up panel: whether to add it, and its years. */
interface StageChoice {
  enabled: boolean;
  /** The years to add, as typed: "Year 1, Year 2". */
  names: string;
}

export type SetupChoices = Record<string, StageChoice>;

export interface PlannedClass {
  name: string;
  stage: string;
}

/** Stages that are a choice beyond a school's core years, off until asked for. */
const OPTIONAL = new Set(["pre-primary", "senior-secondary"]);

/**
 * What setting up proposes: every stage the institution runs, each with its country's year names.
 * The core stages start ticked; early years and the last school years start unticked, unless they
 * are all the institution runs.
 */
export function defaultChoices(stages: readonly Stage[]): SetupChoices {
  const core = stages.filter((stage) => !OPTIONAL.has(stage.id));
  return Object.fromEntries(
    stages.map((stage) => [
      stage.id,
      {
        enabled: core.length === 0 || core.includes(stage),
        names: stage.years.join(", "),
      },
    ]),
  );
}

export function splitList(value: string): string[] {
  return value
    .split(/[\n,;]+/)
    .map((item) => item.replace(/\s+/g, " ").trim())
    .filter(Boolean);
}

/** The classes the choices add up to, in the order of the stages, with duplicates dropped. */
export function planClasses(choices: SetupChoices, stages: readonly Stage[]): PlannedClass[] {
  const seen = new Set<string>();
  const planned: PlannedClass[] = [];
  for (const stage of stages) {
    const choice = choices[stage.id];
    if (!choice?.enabled) continue;
    for (const name of splitList(choice.names)) {
      if (seen.has(name.toLowerCase())) continue;
      seen.add(name.toLowerCase());
      planned.push({ name, stage: stage.id });
    }
  }
  return planned;
}

/**
 * A name for a group added with one press: the number after the last one, or "New" and the
 * institution's word for a group ("New class", "New programme").
 */
export function suggestName(existing: readonly string[], groupWord = "class"): string {
  const last = existing.at(-1);
  const match = last ? /^(.*?)(\d+)\s*$/.exec(last) : null;
  const plain = `New ${groupWord}`;
  const candidate =
    match?.[1] !== undefined && match[2] !== undefined
      ? `${match[1]}${Number(match[2]) + 1}`
      : plain;
  const taken = new Set(existing.map((name) => name.toLowerCase()));
  if (!taken.has(candidate.toLowerCase())) return candidate;
  for (let index = 2; ; index += 1) {
    const numbered = `${plain} ${index}`;
    if (!taken.has(numbered.toLowerCase())) return numbered;
  }
}
