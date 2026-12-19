import { Text } from "@repo/ui";

import { STEPS } from "./import-panel-types";

export function StepList({ current }: { current: number }) {
  return (
    <ol
      className={
        "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-ai_center slatepencil-gap_2 slatepencil-p_0"
      }
      aria-label="Import steps"
    >
      {STEPS.map((label, index) => (
        <li
          key={label}
          className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
          aria-current={index === current ? "step" : undefined}
        >
          <Text
            render={<span />}
            weight={index === current ? "medium" : "regular"}
            color={index === current ? "primary" : "tertiary"}
          >
            {index + 1}. {label}
          </Text>
          {index < STEPS.length - 1 ? (
            <Text color="light" render={<span aria-hidden />}>
              ›
            </Text>
          ) : null}
        </li>
      ))}
    </ol>
  );
}
