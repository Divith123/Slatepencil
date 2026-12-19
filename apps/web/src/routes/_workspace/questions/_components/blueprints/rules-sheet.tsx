import type { BlueprintDto } from "@/lib/domain/questions";
import { InlineBanner, Text } from "@repo/ui";

import { describeRule } from "../../_lib/blueprints/rule-state";

/** The rules of a blueprint that no longer changes, each with how many approved questions meet it now. */
export function RulesSheet({ blueprint }: { blueprint: BlueprintDto }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
      }
    >
      <InlineBanner placement="embedded" status="neutral">
        {blueprint.status === "draft"
          ? `${blueprint.createdByName} is writing this blueprint. Only they, or those who oversee the question bank, can change it.`
          : "An approved blueprint does not change. Make a copy from the left to change what it asks for."}
      </InlineBanner>
      <ol
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
        }
      >
        {blueprint.rules.map((rule, index) => (
          <li
            key={index}
            className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}
          >
            <Text weight="medium">{describeRule(rule)}</Text>
            <Text color={rule.available < rule.count ? "warning" : "tertiary"}>
              {`${rule.available} approved ${rule.available === 1 ? "question meets" : "questions meet"} it now.`}
            </Text>
          </li>
        ))}
      </ol>
    </div>
  );
}
