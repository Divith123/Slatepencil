import {
  QUESTION_LIMITS,
  blueprintProblems,
  type BlueprintRule,
  type Difficulty,
} from "@/lib/domain/questions";

/** A rule as it is edited: `key` names its row on screen. */
export interface EditableRule {
  key: string;
  tag: string | null;
  difficulty: Difficulty | null;
  count: number;
}

export const rulesFrom = (rules: readonly BlueprintRule[]): EditableRule[] =>
  rules.map((rule, index) => ({ key: `rule-${index}`, ...rule }));

const nextKey = (rules: readonly EditableRule[]): string => {
  const used = rules.map((rule) => Number(/^rule-(\d+)$/.exec(rule.key)?.[1] ?? -1));
  return `rule-${Math.max(-1, ...used) + 1}`;
};

export const canAddRule = (rules: readonly EditableRule[]): boolean =>
  rules.length < QUESTION_LIMITS.rules;

export const addRule = (rules: readonly EditableRule[]): EditableRule[] =>
  canAddRule(rules)
    ? [...rules, { key: nextKey(rules), tag: null, difficulty: null, count: 1 }]
    : [...rules];

export const toRules = (rules: readonly EditableRule[]): BlueprintRule[] =>
  rules.map(({ tag, difficulty, count }) => ({ tag, difficulty, count }));

/** What is wrong with the rules, in words; empty when a paper can be drawn from them. */
export const ruleProblems = (rules: readonly EditableRule[]): string[] =>
  blueprintProblems(toRules(rules));

/** How many questions a paper holds when every rule is met. */
export const paperSize = (rules: readonly EditableRule[]): number =>
  rules.reduce((sum, rule) => sum + rule.count, 0);

/** Whether two sets of rules say the same thing, so a save would change nothing. */
export const sameRules = (a: readonly EditableRule[], b: readonly EditableRule[]): boolean =>
  a.length === b.length &&
  a.every((rule, index) => {
    const other = b[index]!;
    return (
      rule.tag === other.tag && rule.difficulty === other.difficulty && rule.count === other.count
    );
  });

/** The rule said in words: `3 easy questions tagged algebra`. */
export function describeRule(rule: BlueprintRule): string {
  const level = rule.difficulty === null ? "" : `${rule.difficulty} `;
  const noun = rule.count === 1 ? "question" : "questions";
  const tagged = rule.tag === null ? "" : ` tagged ${rule.tag}`;
  return `${rule.count} ${level}${noun}${tagged}`;
}
