import type { ReactNode } from "react";

import { Heading } from "@repo/ui";

/** The top of a record's details column: its name and, under it, tags that say where it stands. */
export function AsideHeading({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"}
    >
      <Heading level={2} size="lg">
        {title}
      </Heading>
      <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1.5"}>
        {children}
      </div>
    </div>
  );
}
