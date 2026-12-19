import type { ReactNode } from "react";

import { Heading, PageContent, Text } from "@repo/ui";

/**
 * What every settings page sits in: one centred column of sections, the page named at the top and
 * a single line about what it holds. The sections below do their own spacing, so nothing else is
 * drawn here — no cards, no borders, just the column.
 */
export function SettingsPage({
  title,
  description,
  children,
}: {
  title: string;
  /** One sentence under the title, in the page's own words. */
  description?: string;
  children: ReactNode;
}) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov-y_auto"
      }
    >
      <PageContent>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Heading level={1} size="lg">
            {title}
          </Heading>
          {description ? <Text color="secondary">{description}</Text> : null}
        </div>
        {children}
      </PageContent>
    </div>
  );
}
