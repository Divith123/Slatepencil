import { useState } from "react";

import {
  Button,
  Checkbox,
  Heading,
  IconX,
  Input,
  LightIconButton,
  SidePanel,
  Tag,
  Text,
  useToast,
} from "@repo/ui";

import { createClasses } from "../_lib/classes-api";
import { defaultChoices, planClasses, splitList, type SetupChoices } from "../_lib/plan";
import { stagesOf } from "../_lib/stages";
import { counted, lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import type { SchoolClass } from "@/lib/directory/classes";

/**
 * Sets up the classes of a school in one go: which stages it runs, what it calls its classes and
 * which sections each has. Every choice can be changed afterwards class by class.
 */
export function SetupPanel({
  onCreated,
  onClose,
}: {
  onCreated: (created: SchoolClass[]) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const { enqueueToast } = useToast();
  const stages = stagesOf(terms);
  const [choices, setChoices] = useState<SetupChoices>(() => defaultChoices(stages));
  const [sections, setSections] = useState("A, B");
  const [busy, runBusy] = useBusy();

  const planned = planClasses(choices, stages);
  const sectionCount = splitList(sections).length;

  function change(stageId: string, patch: Partial<SetupChoices[string]>) {
    setChoices((current) => {
      const previous = current[stageId];
      return previous ? { ...current, [stageId]: { ...previous, ...patch } } : current;
    });
  }

  async function create() {
    await runBusy(async () => {
      try {
        const result = await createClasses(planned, sections);
        if (result.created.length > 0) {
          enqueueToast({
            variant: "success",
            children: `${counted(result.created.length, terms.group)} added`,
            duration: 2000,
          });
        }
        if (result.skipped.length > 0) {
          enqueueToast({
            variant: "info",
            children: `Already there: ${result.skipped.join(", ")}`,
            duration: 4000,
          });
        }
        onCreated(result.created);
      } catch (failure) {
        enqueueToast({
          variant: "error",
          children:
            failure instanceof Error
              ? failure.message
              : `The ${lower(terms.group.many)} could not be added.`,
          duration: 5000,
        });
      }
    });
  }

  return (
    <>
      <SidePanel.TopBar
        start={<Text weight="medium">{`Set up ${lower(terms.group.many)}`}</Text>}
        end={
          <LightIconButton size="sm" emphasis="subtle" aria-label="Close panel" onClick={onClose}>
            <IconX />
          </LightIconButton>
        }
      />
      <SidePanel.Body>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-p_3"
          }
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_1"
            }
          >
            <Heading level={2} size="lg">
              {`Which stages does your ${lower(terms.institution.one)} run?`}
            </Heading>
            <Text color="tertiary">{`Change any of it later, ${lower(terms.group.one)} by ${lower(terms.group.one)}.`}</Text>
          </div>

          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
            {stages.map((stage) => {
              const choice = choices[stage.id];
              if (!choice) return null;
              return (
                <div
                  key={stage.id}
                  className={
                    "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-px_3 slatepencil-py_2"
                  }
                  data-enabled={choice.enabled || undefined}
                >
                  <Checkbox
                    checked={choice.enabled}
                    onCheckedChange={(checked) => change(stage.id, { enabled: checked })}
                  >
                    <Tag color={stage.color} weight="medium">
                      {stage.label}
                    </Tag>
                  </Checkbox>
                  {choice.enabled ? (
                    <div className={"slatepencil-ps_6"}>
                      <Input
                        size="sm"
                        aria-label={`${stage.label}: ${lower(terms.group.one)} names`}
                        placeholder={stage.years.join(", ")}
                        value={choice.names}
                        onValueChange={(names) => change(stage.id, { names })}
                      />
                    </div>
                  ) : null}
                </div>
              );
            })}
          </div>

          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_1"
            }
          >
            <Text weight="medium">{`${terms.section.many} in each ${lower(terms.group.one)}`}</Text>
            <Input
              size="sm"
              aria-label={terms.section.many}
              placeholder="A, B, C"
              value={sections}
              onValueChange={setSections}
            />
          </div>
        </div>
      </SidePanel.Body>
      <SidePanel.Footer>
        <Text color="tertiary" className={"slatepencil-me_auto"}>
          {planned.length === 0
            ? "Nothing chosen yet"
            : `${counted(planned.length, terms.group)}${
                sectionCount > 0
                  ? ` · ${counted(planned.length * sectionCount, terms.section)}`
                  : ""
              }`}
        </Text>
        <Button
          variant="solid"
          color="accent"
          loading={busy}
          disabled={planned.length === 0}
          onClick={() => void create()}
        >
          {`Create ${lower(terms.group.many)}`}
        </Button>
      </SidePanel.Footer>
    </>
  );
}
