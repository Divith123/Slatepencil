import { Heading, Text } from "@repo/ui";

import { StepItem } from "./step-item";

interface StepHeadingProps {
  title: string;
  subtitle?: string;
}

/** The title and the one line under it, entering as the first two blocks of a step. */
export function StepHeading({ title, subtitle }: StepHeadingProps) {
  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
      <StepItem index={0}>
        <Heading level={1} size="xl">
          {title}
        </Heading>
      </StepItem>
      {subtitle ? (
        <StepItem index={1}>
          <Text color="secondary" render={<p />}>
            {subtitle}
          </Text>
        </StepItem>
      ) : null}
    </div>
  );
}
