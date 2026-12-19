import { useMemo, useState } from "react";

import {
  QUESTION_LIMITS,
  type BlueprintDto,
  type Difficulty,
  type QuestionTagDto,
} from "@/lib/domain/questions";
import {
  Button,
  Field,
  IconPlus,
  IconTrash,
  Input,
  LightIconButton,
  NumberStepper,
  Text,
} from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { saveBlueprint } from "../../_lib/blueprints/blueprints-api";
import { DIFFICULTY_LABELS } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { EditorFrame } from "@/routes/_components/forms/frames/editor-frame";
import {
  addRule,
  canAddRule,
  paperSize,
  ruleProblems,
  rulesFrom,
  sameRules,
  toRules,
  type EditableRule,
} from "../../_lib/blueprints/rule-state";

const LEVELS = (["easy", "medium", "hard"] as const).map((value) => ({
  value,
  label: DIFFICULTY_LABELS[value],
}));

/**
 * The rules of a draft blueprint: each takes some questions of a tag and a level, either left open.
 * It is saved whole. How many approved questions meet a rule is shown once the rule is saved, so
 * the count is never guessed from what is still being typed.
 */
export function RuleEditor({
  blueprint,
  tags,
  onChanged,
}: {
  blueprint: BlueprintDto;
  tags: readonly QuestionTagDto[];
  onChanged: (next: BlueprintDto) => void;
}) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [name, setName] = useState(blueprint.name);
  const [rules, setRules] = useState(() => rulesFrom(blueprint.rules));
  const [saved, setSaved] = useState({ name: blueprint.name, rules: rulesFrom(blueprint.rules) });
  const problems = useMemo(() => ruleProblems(rules), [rules]);
  const dirty = name.trim() !== saved.name || !sameRules(rules, saved.rules);
  const nameMissing = name.trim() === "";

  const change = (key: string, patch: Partial<EditableRule>) =>
    setRules((current) => current.map((rule) => (rule.key === key ? { ...rule, ...patch } : rule)));

  const save = () =>
    runBusy(async () => {
      try {
        const next = await saveBlueprint(blueprint.id, {
          name: name.trim(),
          rules: toRules(rules),
        });
        const adopted = { name: next.name, rules: rulesFrom(next.rules) };
        setName(adopted.name);
        setRules(adopted.rules);
        setSaved(adopted);
        onChanged(next);
      } catch (failure) {
        fail(failure);
      }
    });

  /** How many approved questions the saved form of this rule finds; unknown while it is being changed. */
  const available = (rule: EditableRule): number | null => {
    const before = blueprint.rules[saved.rules.findIndex((one) => one.key === rule.key)];
    return before && before.tag === rule.tag && before.difficulty === rule.difficulty
      ? before.available
      : null;
  };

  const tagOptions = (current: string | null) => {
    const known = tags.map((one) => ({
      value: one.tag,
      label: `${one.tag} (${plural(one.ready, "question")} ready)`,
    }));
    return current !== null && !tags.some((one) => one.tag === current)
      ? [{ value: current, label: current }, ...known]
      : known;
  };

  return (
    <EditorFrame
      status={`${dirty ? "Changes not saved. " : ""}A paper takes ${plural(paperSize(rules), "question")}.`}
      onSubmit={() => {
        if (!busy && dirty && !nameMissing) void save();
      }}
      actions={
        <Button
          variant="solid"
          color="accent"
          loading={busy}
          disabled={!dirty || nameMissing}
          onClick={() => void save()}
        >
          Save blueprint
        </Button>
      }
    >
      <Field.Root>
        <Field.Label htmlFor="blueprint-name">Name</Field.Label>
        <Input
          id="blueprint-name"
          value={name}
          maxLength={QUESTION_LIMITS.name}
          autoComplete="off"
          onValueChange={setName}
        />
      </Field.Root>

      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
        <Text weight="medium">Rules</Text>
        <Text color="tertiary">
          Each rule takes that many questions from the approved ones. A question is never taken
          twice, so rules that could use the same question share the bank between them.
        </Text>
        {rules.length === 0 ? (
          <Text color="secondary">No rules yet. Add one to say what a paper takes.</Text>
        ) : (
          <ol
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
            }
          >
            {rules.map((rule, index) => {
              const found = available(rule);
              return (
                <li
                  key={rule.key}
                  className={
                    "slatepencil-d_grid slatepencil-grid-tc_minmax(0,_2fr)_minmax(0,_1fr)_128px_auto slatepencil-ai_start slatepencil-gap_2 mdDown:slatepencil-grid-tc_minmax(0,_1fr)_minmax(0,_1fr)"
                  }
                >
                  <OptionSelect
                    label={`Rule ${index + 1}: tag`}
                    value={rule.tag}
                    noneLabel="Any tag"
                    placeholder="Any tag"
                    options={tagOptions(rule.tag)}
                    onChange={(tag) => change(rule.key, { tag })}
                  />
                  <OptionSelect
                    label={`Rule ${index + 1}: level`}
                    value={rule.difficulty}
                    noneLabel="Any level"
                    placeholder="Any level"
                    options={LEVELS}
                    onChange={(next) => change(rule.key, { difficulty: next as Difficulty | null })}
                  />
                  <NumberStepper
                    aria-label={`Rule ${index + 1}: how many questions`}
                    min={1}
                    max={QUESTION_LIMITS.perRule}
                    step={1}
                    value={rule.count}
                    onValueChange={(next) => change(rule.key, { count: Math.round(next ?? 1) })}
                  />
                  <LightIconButton
                    aria-label={`Remove rule ${index + 1}`}
                    tooltip="Remove rule"
                    onClick={() =>
                      setRules((current) => current.filter((one) => one.key !== rule.key))
                    }
                  >
                    <IconTrash />
                  </LightIconButton>
                  <Text
                    color={found !== null && found < rule.count ? "warning" : "tertiary"}
                    className={"slatepencil-grid-c_1_/_-1"}
                  >
                    {found === null
                      ? "Save to count the questions that meet it."
                      : found < rule.count
                        ? `Only ${plural(found, "approved question")} ${found === 1 ? "meets" : "meet"} it, and it asks for ${rule.count}.`
                        : `${plural(found, "approved question")} ${found === 1 ? "meets" : "meet"} it.`}
                  </Text>
                </li>
              );
            })}
          </ol>
        )}
        <div>
          <Button
            variant="ghost"
            disabled={!canAddRule(rules)}
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={() => setRules((current) => addRule(current))}
          >
            Add a rule
          </Button>
        </div>
      </div>

      {problems.length > 0 ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Text weight="medium">Before it can be approved</Text>
          <ul className={"slatepencil-m_0 slatepencil-ps_5"}>
            {problems.map((problem) => (
              <li key={problem}>
                <Text color="secondary">{problem}</Text>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </EditorFrame>
  );
}
