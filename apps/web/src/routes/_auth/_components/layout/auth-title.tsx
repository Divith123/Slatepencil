import type { ReactNode } from "react";

import { Heading, Text } from "@repo/ui";

export interface AuthTitleProps {
  title: string;
  subtitle?: ReactNode;
}

/** The left-aligned title of an auth card, with the subtitle 4px under it. */
export function AuthTitle({ title, subtitle }: AuthTitleProps) {
  return (
    <div className={"slatepencil-w_100%"}>
      <Heading level={1} size="xl" className={"slatepencil-ta_start"}>
        {title}
      </Heading>
      {subtitle ? (
        <Text
          color="secondary"
          className={"slatepencil-mt_1 slatepencil-d_block slatepencil-ta_start"}
        >
          {subtitle}
        </Text>
      ) : null}
    </div>
  );
}
